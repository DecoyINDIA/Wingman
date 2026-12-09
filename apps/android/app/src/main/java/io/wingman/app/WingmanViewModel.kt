package io.wingman.app

import android.app.Application
import android.net.Uri
import androidx.lifecycle.AndroidViewModel
import androidx.lifecycle.SavedStateHandle
import androidx.lifecycle.viewModelScope
import io.wingman.app.background.ReminderNotifications
import io.wingman.app.background.ReminderScheduling
import io.wingman.app.core.*
import io.wingman.app.security.ProviderConnection
import kotlinx.coroutines.CancellationException
import kotlinx.coroutines.CoroutineScope
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.Job
import kotlinx.coroutines.delay
import kotlinx.coroutines.flow.MutableStateFlow
import kotlinx.coroutines.flow.StateFlow
import kotlinx.coroutines.flow.asStateFlow
import kotlinx.coroutines.flow.update
import kotlinx.coroutines.launch
import kotlinx.coroutines.withContext
import org.json.JSONObject
import java.time.Instant
import java.time.ZoneId
import java.util.Arrays
import java.util.Locale

data class WingmanState(
    val loading: Boolean = true, val busy: Boolean = false, val error: String? = null,
    val notice: String? = null, val snapshot: Snapshot? = null,
    val conversationId: String? = null, val messages: List<ChatMessage> = emptyList(),
    val sending: Boolean = false, val streamingText: String = "",
    val memories: List<Memory> = emptyList(), val memoryQuery: String = "", val moreMemories: Boolean = false,
    val memorySaveReceipt: Long = 0,
    val tasks: List<CompanionTask> = emptyList(), val proposal: TaskProposal? = null,
    val latestBrief: DailyBrief? = null, val acknowledgedBriefIds: Set<String> = emptySet(),
    val activity: List<ActivityEvent> = emptyList(),
    val connected: Boolean = false, val connectionLocked: Boolean = false,
    val connectionModel: String = "", val connectionProtocol: String = "",
    val models: List<ModelChoice> = emptyList(), val recommendedModel: ModelChoice? = null,
    val discovering: Boolean = false,
    val quotaStatus: OpenRouterQuotaStatus? = null,
    val freeLimitReached: Boolean = false,
    val chatError: NormalizedChatError? = null,
    val onboardingLanguage: String = "en",
    val openSettingsAfterCreate: Boolean = false,
    val needsYou: List<NeedsYouItem> = emptyList(),
    val sharedText: String? = null,
    val scamCheckResult: ScamCheckResult? = null,
    val scamChecking: Boolean = false,
    val shareReminderProposal: TaskProposal? = null,
    val shareError: String? = null,
    val pendingRestore: PendingRestore? = null
) {
    val activeBrief: DailyBrief?
        get() = latestBrief?.takeIf { it.runId !in acknowledgedBriefIds }
    val activeReminderCount: Int
        get() = tasks.count { it.action != "brief" && it.state !in setOf("completed", "failed", "cancelled") }
    val selectedLanguage: String
        get() = normalizeBriefLanguage(snapshot?.settings?.language ?: onboardingLanguage)
    val uiLanguage: String
        get() = normalizeUiLanguage(selectedLanguage)
}

interface CredentialGateway {
    suspend fun load(): ProviderConnection?
    suspend fun save(connection: ProviderConnection)
    suspend fun disconnect()
}

interface SavedStateGateway {
    fun getConversationId(): String?
    fun setConversationId(id: String?)
    fun getComposer(): String
    fun setComposer(text: String)
}

class WingmanController(
    private val gateway: CompanionGateway,
    private val briefStore: BriefDismissalStore,
    private val credentials: CredentialGateway,
    private val savedState: SavedStateGateway,
    private val scope: CoroutineScope,
    private val openRouterQuota: OpenRouterQuotaStore = InMemoryOpenRouterQuotaStore(),
    private val reconcileReminders: suspend () -> Unit = {},
    private val showNotification: (Notice, String) -> String = { _, _ -> "permission_denied" },
    private val defaultZoneId: () -> String = { ZoneId.systemDefault().id },
    private val clock: () -> Long = { Instant.now().epochSecond },
    private val deleteTempFile: (String) -> Unit = { path -> runCatching { java.io.File(path).delete() } },
    initialLanguage: String = "en",
    autoRefresh: Boolean = true
) {
    private val state = MutableStateFlow(
        WingmanState(
            acknowledgedBriefIds = briefStore.acknowledgedIds(),
            onboardingLanguage = normalizeBriefLanguage(initialLanguage)
        )
    )
    val ui: StateFlow<WingmanState> = state.asStateFlow()
    private var searchJob: Job? = null
    private var sendJob: Job? = null
    private var discoveryJob: Job? = null
    private var activeHandle: String? = null
    private var pendingConnection: ProviderConnection? = null

    init {
        if (autoRefresh) refresh()
    }

    fun draft(text: String) { savedState.setComposer(text) }
    fun clearError() { state.update { it.copy(error = null, chatError = null) } }
    fun clearNotice() { state.update { it.copy(notice = null) } }
    fun clearProposal() { state.update { it.copy(proposal = null) } }
    fun consumeOpenSettingsAfterCreate() { state.update { it.copy(openSettingsAfterCreate = false) } }

    fun setOnboardingLanguage(language: String) {
        val normalized = normalizeBriefLanguage(language)
        state.update { it.copy(onboardingLanguage = normalized) }
    }

    fun resetProviderSetup() {
        discoveryJob?.cancel()
        clearPendingConnection()
        state.update { it.copy(models = emptyList(), recommendedModel = null, discovering = false) }
    }

    private fun clearPendingConnection() {
        pendingConnection?.clear()
        pendingConnection = null
    }

    fun acknowledgeBrief(runId: String) {
        briefStore.markAcknowledged(runId)
        state.update { it.copy(acknowledgedBriefIds = it.acknowledgedBriefIds + runId) }
    }

    private fun isHindiUi(): Boolean = state.value.uiLanguage == "hi"

    private fun safeKeystoreError(): String = if (isHindiUi()) {
        "एन्क्रिप्टेड कनेक्शन अनलॉक नहीं हो सका। आपका साथी और यादें सुरक्षित हैं। सेटिंग्स में कनेक्शन रीसेट करके कुंजी दोबारा जोड़ें।"
    } else {
        "The encrypted connection could not be unlocked. Your companion and memories are unaffected. Reset it in Settings, then reconnect your provider."
    }

    private fun safeError(error: Throwable): String = when (error) {
        is WingmanException -> when (error.code) {
            "rate_limited", "rate_limit", "free_limit_reached", "consent_required", "consent_needed",
            "connection_required", "cancelled", "consumer_closed", "unauthorized", "permission_denied",
            "policy_hold", "paid_usage_disabled", "unverified_pricing", "model_unavailable",
            "unsupported_capability", "provider_unavailable", "network", "timeout",
            "response_too_large", "malformed_response", "truncated_stream", "redirect_blocked",
            "endpoint_blocked", "content_blocked" -> {
                val normalized = ChatErrorTaxonomy.classify(error.code, error.retryAfterSeconds)
                ChatErrorTaxonomy.formatMessage(state.value.uiLanguage, normalized)
            }
            else -> (error.message ?: if (isHindiUi()) "यह कार्य पूरा नहीं हो सका।" else "The action could not be completed.") +
                (error.retryAfterSeconds?.takeIf { it > 0 }?.let {
                    if (isHindiUi()) " $it सेकंड में फिर कोशिश करें।" else " Try again in $it seconds."
                } ?: "")
        }
        is LinkageError -> if (isHindiUi()) {
            "नेटिव इंजन लोड नहीं हो सका। सत्यापित Wingman बिल्ड दोबारा इंस्टॉल करें।"
        } else {
            "The native engine could not load. Reinstall a verified Wingman build."
        }
        else -> if (isHindiUi()) {
            "Wingman परिणाम की पुष्टि नहीं कर सका। दोबारा कोशिश करने से पहले रिफ्रेश करें।"
        } else {
            "Wingman couldn’t confirm the result. Refresh before trying again."
        }
    }

    internal fun action(block: suspend () -> Unit): Job? {
        if (state.value.busy) return null
        return scope.launch {
            state.update { it.copy(busy = true, error = null) }
            try { block() }
            catch (e: CancellationException) { throw e }
            catch (e: Throwable) { state.update { it.copy(error = safeError(e)) } }
            finally { state.update { it.copy(busy = false, loading = false) } }
        }
    }

    fun refresh() = action { refreshNow() }

    suspend fun refreshNow() {
        val now = clock()
        gateway.syncBriefTask(now)
        val snapshot = gateway.snapshot()
        val tasks = gateway.tasks()
        val activity = gateway.activity()
        val latestBrief = gateway.latestBrief()
        val needsYou = gateway.needsYouQueue()
        val acknowledged = briefStore.acknowledgedIds()
        val quota = openRouterQuota.status(now)
        state.update {
            it.copy(
                snapshot = snapshot, tasks = tasks, activity = activity,
                latestBrief = latestBrief, needsYou = needsYou, acknowledgedBriefIds = acknowledged,
                loading = false, connectionLocked = false,
                quotaStatus = quota
            )
        }
        val connection = try {
            credentials.load()
        } catch (_: Exception) {
            state.update { it.copy(connectionLocked = true, error = safeKeystoreError()) }
            null
        }
        try {
            val protocol = connection?.protocol.orEmpty()
            val model = connection?.model.orEmpty()
            val limitHit = protocol == "open_router" && quota.isLimitReached
            state.update {
                it.copy(
                    connected = connection != null,
                    connectionModel = model,
                    connectionProtocol = protocol,
                    freeLimitReached = limitHit
                )
            }
        } finally {
            connection?.clear()
        }
        val current = savedState.getConversationId()
        if (current != null && snapshot.conversations.any { it.id == current }) {
            val messages = gateway.messages(current)
            state.update { it.copy(conversationId = current, messages = messages) }
        }
        reconcileReminders()
    }

    private suspend fun reload() {
        val snapshot = gateway.snapshot()
        val tasks = gateway.tasks()
        val activity = gateway.activity()
        val latestBrief = gateway.latestBrief()
        val needsYou = gateway.needsYouQueue()
        val quota = openRouterQuota.status(clock())
        state.update {
            it.copy(
                snapshot = snapshot, tasks = tasks, activity = activity,
                latestBrief = latestBrief, needsYou = needsYou,
                acknowledgedBriefIds = briefStore.acknowledgedIds(),
                quotaStatus = quota,
                freeLimitReached = it.connectionProtocol == "open_router" && quota.isLimitReached
            )
        }
        reconcileReminders()
    }

    fun createCompanion(
        name: String,
        personality: String,
        instructions: String,
        language: String? = null,
        scheduleSelfTestReminder: Boolean = false,
        openAiSetupAfter: Boolean = false
    ) = action {
        val isInitialCreate = state.value.snapshot?.companion == null
        gateway.saveCompanion(name.trim(), personality.trim(), instructions.trim(), state.value.snapshot?.companion?.version)
        val current = state.value.snapshot?.settings ?: Settings()
        val targetLang = normalizeBriefLanguage(language ?: current.language)
        if (isInitialCreate) {
            gateway.saveSettings(current.copy(timezone = defaultZoneId(), language = targetLang))
        }
        var selfTestScheduled = false
        if (isInitialCreate && scheduleSelfTestReminder) {
            selfTestScheduled = runCatching {
                val proposal = gateway.proposeTask("Remind me in 1 minute to check Wingman delivery", defaultZoneId())
                gateway.confirmTask(proposal)
                true
            }.getOrDefault(false)
        }
        reload()
        val savedNotice = when {
            isHindiUi() && selfTestScheduled -> "साथी सहेजा गया और 1-मिनट का सेल्फ़-टेस्ट रिमाइंडर सेट हुआ।"
            isHindiUi() -> "साथी सहेजा गया।"
            selfTestScheduled -> "Companion saved with a 1-minute self-test reminder."
            else -> "Companion saved."
        }
        state.update { it.copy(notice = savedNotice, openSettingsAfterCreate = openAiSetupAfter) }
    }

    fun updateSettings(settings: Settings) = action { updateSettingsNow(settings) }

    suspend fun updateSettingsNow(settings: Settings) {
        if (!settings.remoteAiEnabled) stopSending()
        gateway.saveSettings(settings.copy(shareSensitive = false))
        gateway.syncBriefTask(clock())
        reload()
    }

    fun switchToRung0() = action {
        stopSending()
        val current = state.value.snapshot?.settings ?: Settings()
        gateway.saveSettings(current.copy(remoteAiEnabled = false, shareSensitive = false))
        state.update {
            it.copy(
                error = null,
                chatError = null,
                notice = if (isHindiUi()) {
                    "फ़ोन-ओनली मोड (Rung 0) सक्रिय है। रिमाइंडर, यादें और दैनिक ब्रीफ़ ऑफ़लाइन काम करेंगे।"
                } else {
                    "Switched to phone-only mode (Rung 0). Reminders, memory, and daily brief work offline."
                }
            )
        }
        reload()
    }

    fun newConversation() = action {
        if (state.value.sending) return@action
        val conversation = gateway.createConversation("A new conversation")
        savedState.setConversationId(conversation.id)
        state.update { it.copy(conversationId = conversation.id, messages = emptyList()) }
        reload()
    }

    fun openConversation(id: String) = action {
        if (state.value.sending) return@action
        val messages = gateway.messages(id)
        savedState.setConversationId(id)
        state.update { it.copy(conversationId = id, messages = messages) }
    }

    fun olderMessages() = action {
        val current = state.value
        val id = current.conversationId ?: return@action
        val before = current.messages.firstOrNull()?.sequence ?: return@action
        val older = gateway.messages(id, before)
        state.update {
            it.copy(
                messages = (older + it.messages).distinctBy(ChatMessage::id),
                notice = if (older.isEmpty()) {
                    if (isHindiUi()) "आप इस बातचीत की शुरुआत में हैं।" else "You’re at the start of this conversation."
                } else null
            )
        }
    }

    fun send() {
        if (state.value.sending || state.value.busy) return
        val prompt = savedState.getComposer().trim()
        if (prompt.isBlank()) return
        if (prompt.length > 32_000) {
            state.update {
                it.copy(
                    error = if (isHindiUi()) "कृपया संदेश 32,000 अक्षरों से कम रखें।"
                    else "Keep this message below 32,000 characters."
                )
            }
            return
        }
        if (state.value.snapshot?.settings?.remoteAiEnabled != true) {
            val consentError = NormalizedChatError(ChatErrorCategory.CONSENT_NEEDED)
            state.update {
                it.copy(
                    chatError = consentError,
                    error = ChatErrorTaxonomy.formatMessage(it.uiLanguage, consentError)
                )
            }
            return
        }
        sendJob = scope.launch {
            var terminalObserved = false
            var loadedConnection: ProviderConnection? = null
            var isOpenRouter = false
            var sentAtLocalLimit = false
            state.update { it.copy(sending = true, streamingText = "", error = null, chatError = null) }
            try {
                val connection = try {
                    credentials.load()
                } catch (_: Exception) {
                    state.update {
                        it.copy(
                            connectionLocked = true,
                            connected = false,
                            chatError = NormalizedChatError(ChatErrorCategory.ROUTE_UNAVAILABLE),
                            error = safeKeystoreError()
                        )
                    }
                    return@launch
                } ?: run {
                    val consentError = NormalizedChatError(ChatErrorCategory.CONSENT_NEEDED)
                    state.update {
                        it.copy(
                            chatError = consentError,
                            error = ChatErrorTaxonomy.formatMessage(it.uiLanguage, consentError)
                        )
                    }
                    return@launch
                }
                loadedConnection = connection
                isOpenRouter = connection.protocol == "open_router"
                val now = clock()
                // The native router enforces the daily limit; local fast paths still work at the limit.
                val routeState = if (isOpenRouter) {
                    val status = openRouterQuota.status(now)
                    sentAtLocalLimit = status.isLimitReached
                    status.routeStateJson()
                } else {
                    "{}"
                }
                val id = state.value.conversationId ?: gateway.createConversation(prompt.take(60)).id.also {
                    savedState.setConversationId(it); state.update { s -> s.copy(conversationId = it) }
                }
                val start = gateway.send(connection.requestJson(), id, prompt, routeState)
                val handle = start.handle
                connection.clear()
                if (isOpenRouter && start.usedRemoteQuota) {
                    val updatedQuota = openRouterQuota.recordRequest(now)
                    state.update { it.copy(quotaStatus = updatedQuota) }
                }
                activeHandle = handle
                draft("")
                val messages = gateway.messages(id)
                state.update { it.copy(messages = messages) }
                var done = false
                val started = Instant.now()
                while (!done) {
                    val batch = gateway.poll(handle)
                    batch.events.forEach { event ->
                        when (event.getString("type")) {
                            "delta" -> state.update { it.copy(streamingText = it.streamingText + event.getString("text")) }
                            "error" -> {
                                val normalized = ChatErrorTaxonomy.classify(
                                    event.optStringOrNull("code"),
                                    event.optLongOrNull("retry_after_seconds")
                                )
                                if (normalized.category == ChatErrorCategory.FREE_LIMIT_REACHED && isOpenRouter) {
                                    val updatedQuota = openRouterQuota.markProviderLimitHit(clock())
                                    state.update {
                                        it.copy(quotaStatus = updatedQuota, freeLimitReached = true)
                                    }
                                }
                                state.update {
                                    it.copy(
                                        chatError = normalized,
                                        error = ChatErrorTaxonomy.formatMessage(it.uiLanguage, normalized)
                                    )
                                }
                            }
                            "done", "usage" -> Unit
                            else -> throw WingmanException("malformed_response", "Unsupported stream event.")
                        }
                    }
                    done = batch.done
                    terminalObserved = done
                    if (!done && java.time.Duration.between(started, Instant.now()).seconds > 180) {
                        gateway.cancel(handle)
                        throw WingmanException("timeout", "Request timed out.")
                    }
                    if (!done) delay(80)
                }
                val finalMessages = gateway.messages(id)
                state.update { it.copy(messages = finalMessages) }
                reload()
            } catch (cancelled: CancellationException) {
                val cancelledError = NormalizedChatError(ChatErrorCategory.CANCELLED)
                state.update {
                    it.copy(
                        chatError = cancelledError,
                        error = ChatErrorTaxonomy.formatMessage(it.uiLanguage, cancelledError)
                    )
                }
                throw cancelled
            } catch (e: Throwable) {
                val normalized = when (e) {
                    is WingmanException -> ChatErrorTaxonomy.classify(e.code, e.retryAfterSeconds)
                    else -> ChatErrorTaxonomy.classify("route_unavailable")
                }
                if (normalized.category == ChatErrorCategory.FREE_LIMIT_REACHED && isOpenRouter) {
                    // Our own count already explains the refusal; only a provider-reported limit sets the flag.
                    val updatedQuota = if (sentAtLocalLimit) {
                        openRouterQuota.status(clock())
                    } else {
                        openRouterQuota.markProviderLimitHit(clock())
                    }
                    state.update { it.copy(quotaStatus = updatedQuota, freeLimitReached = true) }
                }
                state.update {
                    it.copy(
                        chatError = normalized,
                        error = ChatErrorTaxonomy.formatMessage(it.uiLanguage, normalized)
                    )
                }
            } finally {
                loadedConnection?.clear()
                activeHandle?.let { handle ->
                    withContext(kotlinx.coroutines.NonCancellable) {
                        runCatching { gateway.cancel(handle) }
                        if (!terminalObserved) {
                            // Drain the cancellation receipt before displaying the persisted interrupted result.
                            // This is bounded cleanup, never a second generation request.
                            kotlinx.coroutines.withTimeoutOrNull(4000) {
                                var finished = false
                                while (!finished) {
                                    finished = runCatching { gateway.poll(handle).done }.getOrDefault(true)
                                    if (!finished) delay(80)
                                }
                            }
                        }
                    }
                }
                activeHandle = null
                state.update { it.copy(sending = false, streamingText = "") }
                val id = state.value.conversationId
                if (id != null) withContext(kotlinx.coroutines.NonCancellable) {
                    runCatching { gateway.messages(id) }.onSuccess { messages -> state.update { it.copy(messages = messages) } }
                }
            }
        }
    }

    private suspend fun stopSending() {
        activeHandle?.let { gateway.cancel(it) }
        sendJob?.cancel()
    }

    fun cancelSend() { scope.launch { stopSending() } }

    fun searchMemories(query: String) {
        state.update { it.copy(memoryQuery = query) }
        searchJob?.cancel()
        searchJob = scope.launch {
            delay(180)
            try {
                val memories = gateway.memories(query)
                state.update { it.copy(memories = memories, moreMemories = memories.size == 50) }
            } catch (e: CancellationException) { throw e }
            catch (e: Exception) { state.update { it.copy(error = safeError(e)) } }
        }
    }

    fun loadMoreMemories() = action {
        val query = state.value.memoryQuery
        val memories = gateway.memories(query, state.value.memories.size)
        state.update {
            if (it.memoryQuery != query) it else it.copy(
                memories = (it.memories + memories).distinctBy(Memory::id),
                moreMemories = memories.size == 50
            )
        }
    }

    fun saveMemory(existing: Memory?, content: String, kind: String, sensitive: Boolean, pinned: Boolean, expiresAt: Long? = null) = action {
        searchJob?.cancel()
        val json = existing?.saveJson() ?: JSONObject().put("source", "user").put("confidence", 1.0)
            .put("confirmed", true).put("archived", false)
        json.put("content", content.trim()).put("kind", kind).put("sensitive", sensitive)
            .put("pinned", pinned).put("expires_at", expiresAt ?: JSONObject.NULL)
        gateway.saveMemory(json)
        val query = state.value.memoryQuery
        val memories = gateway.memories(query)
        val savedNotice = if (isHindiUi()) "याद सहेजी गई।" else "Memory saved."
        state.update {
            if (it.memoryQuery != query) it.copy(notice = savedNotice, memorySaveReceipt = it.memorySaveReceipt + 1)
            else it.copy(memories = memories, moreMemories = memories.size == 50, notice = savedNotice,
                memorySaveReceipt = it.memorySaveReceipt + 1)
        }
        reload()
    }

    fun deleteMemory(memory: Memory) = action {
        searchJob?.cancel()
        gateway.deleteMemory(memory)
        val query = state.value.memoryQuery
        val memories = gateway.memories(query)
        val deletedNotice = if (isHindiUi()) "याद इस फ़ोन से हटा दी गई।" else "Memory deleted from this device."
        state.update {
            if (it.memoryQuery != query) it.copy(notice = deletedNotice)
            else it.copy(memories = memories, moreMemories = memories.size == 50, notice = deletedNotice)
        }
        reload()
    }

    fun proposeTask(text: String) = action {
        val zone = state.value.snapshot?.settings?.timezone ?: defaultZoneId()
        val proposal = gateway.proposeTask(text, zone)
        state.update { it.copy(proposal = proposal) }
    }

    fun confirmTask() = action {
        state.value.proposal?.let { gateway.confirmTask(it) }
        state.update {
            it.copy(
                proposal = null,
                notice = if (isHindiUi()) {
                    "रिमाइंडर सहेजा गया। बैटरी सीमाओं से समय बदल सकता है।"
                } else {
                    "Reminder saved. Device timing may vary with battery restrictions."
                }
            )
        }
        reload()
    }

    fun taskState(id: String, target: String) = action { gateway.setTaskState(id, target); reload() }

    fun receiveSharedText(text: String) {
        val trimmed = text.trim().take(32_000)
        if (trimmed.isEmpty()) return
        state.update {
            it.copy(
                sharedText = trimmed,
                scamCheckResult = null,
                scamChecking = false,
                shareReminderProposal = null,
                shareError = null
            )
        }
    }

    fun dismissShareTarget() {
        state.update {
            it.copy(
                sharedText = null,
                scamCheckResult = null,
                scamChecking = false,
                shareReminderProposal = null,
                shareError = null
            )
        }
    }

    fun clearShareReminderProposal() {
        state.update { it.copy(shareReminderProposal = null, shareError = null) }
    }

    fun runScamCheck(text: String) {
        val trimmed = text.trim()
        if (trimmed.isEmpty() || state.value.scamChecking) return
        scope.launch {
            state.update { it.copy(scamChecking = true, shareError = null) }
            try {
                val result = gateway.scamCheck(trimmed, state.value.selectedLanguage)
                state.update { it.copy(scamCheckResult = result) }
            } catch (e: CancellationException) {
                throw e
            } catch (e: Throwable) {
                state.update { it.copy(shareError = safeError(e)) }
            } finally {
                state.update { it.copy(scamChecking = false) }
            }
        }
    }

    private fun shareAction(block: suspend () -> Unit): Job? {
        if (state.value.busy) return null
        return scope.launch {
            state.update { it.copy(busy = true, shareError = null) }
            try {
                block()
            } catch (e: CancellationException) {
                throw e
            } catch (e: Throwable) {
                state.update { it.copy(shareError = safeError(e)) }
            } finally {
                state.update { it.copy(busy = false) }
            }
        }
    }

    fun saveSharedAsMemory(text: String) = shareAction {
        val trimmed = text.trim()
        if (trimmed.isEmpty()) return@shareAction
        searchJob?.cancel()
        val json = JSONObject()
            .put("source", "share")
            .put("confidence", 1.0)
            .put("confirmed", true)
            .put("archived", false)
            .put("content", trimmed.take(4096))
            .put("kind", "semantic")
            .put("sensitive", false)
            .put("pinned", false)
            .put("expires_at", JSONObject.NULL)
        gateway.saveMemory(json)
        val memories = gateway.memories(state.value.memoryQuery)
        val savedNotice = if (isHindiUi()) {
            "साझा किया गया पाठ याद के रूप में सहेजा गया।"
        } else {
            "Saved shared text as memory."
        }
        state.update {
            it.copy(
                memories = memories,
                moreMemories = memories.size == 50,
                memorySaveReceipt = it.memorySaveReceipt + 1,
                sharedText = null,
                scamCheckResult = null,
                scamChecking = false,
                shareReminderProposal = null,
                shareError = null,
                notice = savedNotice
            )
        }
        reload()
    }

    fun proposeSharedReminder(text: String) = shareAction {
        val trimmed = text.trim()
        if (trimmed.isEmpty()) return@shareAction
        val zone = state.value.snapshot?.settings?.timezone ?: defaultZoneId()
        val proposal = gateway.proposeTask(trimmed, zone)
        state.update { it.copy(shareReminderProposal = proposal) }
    }

    fun confirmSharedReminder() = shareAction {
        val proposal = state.value.shareReminderProposal ?: return@shareAction
        gateway.confirmTask(proposal)
        val savedNotice = if (isHindiUi()) {
            "साझा पाठ से रिमाइंडर सहेजा गया।"
        } else {
            "Reminder saved from shared text."
        }
        state.update {
            it.copy(
                sharedText = null,
                scamCheckResult = null,
                scamChecking = false,
                shareReminderProposal = null,
                shareError = null,
                notice = savedNotice
            )
        }
        reload()
    }

    fun acceptTask(id: String) = action {
        gateway.acceptTask(id)
        val acceptedNotice = if (isHindiUi()) {
            "कार्य पूर्ण के रूप में स्वीकृत हुआ।"
        } else {
            "Task marked complete."
        }
        state.update { it.copy(notice = acceptedNotice) }
        reload()
    }

    fun reopenTask(id: String, note: String) = action {
        val trimmed = note.trim()
        if (trimmed.isEmpty()) return@action
        gateway.reopenTask(id, trimmed)
        val reopenedNotice = if (isHindiUi()) {
            "कार्य फिर से खोला गया।"
        } else {
            "Task reopened."
        }
        state.update { it.copy(notice = reopenedNotice) }
        reload()
    }

    fun checkDue() = action { checkDueNow() }

    suspend fun checkDueNow() {
        val now = clock()
        gateway.syncBriefTask(now)
        val briefTaskIds = gateway.tasks().filter { it.action == "brief" }.mapTo(mutableSetOf()) { it.id }
        gateway.runDue(now).filter { it.eligible }.forEach {
            val openScreen = if (it.taskId in briefTaskIds) "Companion" else "Tasks"
            gateway.acknowledgeNotice(it.id, showNotification(it, openScreen))
        }
        reload()
        state.update {
            it.copy(
                notice = if (isHindiUi()) "रिमाइंडर गतिविधि अपडेट हो गई।" else "Reminder activity is up to date."
            )
        }
    }

    fun discover(protocol: String, endpoint: String, key: String, consent: Boolean) {
        val keyChars = key.toCharArray()
        discover(protocol, endpoint, keyChars, consent)
    }

    fun discover(protocol: String, endpoint: String, keyChars: CharArray, consent: Boolean) {
        if (state.value.discovering || state.value.busy) {
            Arrays.fill(keyChars, '\u0000')
            return
        }
        if (!consent) {
            Arrays.fill(keyChars, '\u0000')
            val consentError = NormalizedChatError(ChatErrorCategory.CONSENT_NEEDED)
            state.update {
                it.copy(
                    chatError = consentError,
                    error = ChatErrorTaxonomy.formatMessage(it.uiLanguage, consentError)
                )
            }
            return
        }
        val trimmedChars = trimChars(keyChars)
        Arrays.fill(keyChars, '\u0000')
        if (trimmedChars.isEmpty()) {
            Arrays.fill(trimmedChars, '\u0000')
            state.update {
                it.copy(
                    error = if (isHindiUi()) "अपनी API कुंजी दर्ज करें। यह इस फ़ोन पर एन्क्रिप्ट रहती है।"
                    else "Enter your API key. It stays encrypted on this device."
                )
            }
            return
        }
        val config = try {
            ProviderConnection.fromChars(protocol, endpoint.trim(), "", trimmedChars)
        } finally {
            Arrays.fill(trimmedChars, '\u0000')
        }
        clearPendingConnection()
        discoveryJob = scope.launch {
            state.update { it.copy(discovering = true, models = emptyList(), recommendedModel = null, error = null, chatError = null) }
            try {
                val models = gateway.discover(config.requestJson())
                pendingConnection = config
                val recommended = if (protocol == "open_router") ModelChoice.selectOpenRouterFree(models) else null
                state.update { it.copy(models = models, recommendedModel = recommended) }
                if (models.none { it.isEligibleZeroPrice() }) {
                    state.update {
                        it.copy(
                            notice = if (isHindiUi()) {
                                "कनेक्शन जाँचा गया। कोई मुफ़्त स्ट्रीमिंग मॉडल उपलब्ध नहीं है; सशुल्क और अज्ञात-मूल्य मॉडल अवरुद्ध हैं।"
                            } else {
                                "Connection checked. No eligible zero-price streaming model is available; paid and unknown-price models remain blocked."
                            }
                        )
                    }
                }
            } catch (e: CancellationException) {
                config.clear()
                throw e
            } catch (e: Throwable) {
                config.clear()
                val normalized = when (e) {
                    is WingmanException -> ChatErrorTaxonomy.classify(e.code, e.retryAfterSeconds)
                    else -> ChatErrorTaxonomy.classify("route_unavailable")
                }
                if (normalized.category == ChatErrorCategory.FREE_LIMIT_REACHED && protocol == "open_router") {
                    val updatedQuota = openRouterQuota.markProviderLimitHit(clock())
                    state.update { it.copy(quotaStatus = updatedQuota, freeLimitReached = true) }
                }
                state.update {
                    it.copy(
                        chatError = normalized,
                        error = ChatErrorTaxonomy.formatMessage(it.uiLanguage, normalized)
                    )
                }
            } finally {
                state.update { it.copy(discovering = false) }
            }
        }
    }

    fun connect(model: ModelChoice) = action {
        require(model.isEligibleZeroPrice())
        val pending = pendingConnection ?: throw WingmanException(
            "validate_again",
            if (isHindiUi()) "कृपया पहले अपना कनेक्शन दोबारा सत्यापित करें।" else "Validate your connection again."
        )
        val connection = pending.withModel(model.id)
        try {
            credentials.save(connection)
            // Only clear pendingConnection after the vault write succeeds.
            clearPendingConnection()
        } finally {
            connection.clear()
        }
        val now = clock()
        openRouterQuota.clearProviderLimitFlag(now)
        val quota = openRouterQuota.status(now)
        val settings = state.value.snapshot?.settings ?: Settings()
        gateway.saveSettings(settings.copy(remoteAiEnabled = true, shareSensitive = false))
        state.update {
            it.copy(
                connected = true,
                connectionLocked = false,
                connectionModel = model.id,
                connectionProtocol = connection.protocol,
                models = emptyList(),
                recommendedModel = null,
                quotaStatus = quota,
                freeLimitReached = connection.protocol == "open_router" && quota.isLimitReached,
                chatError = null,
                notice = if (isHindiUi()) {
                    "आपका प्रदाता जुड़ गया है। आपका साथी और यादें Wingman में ही रहते हैं।"
                } else {
                    "Your provider is connected. Your companion and memories stay in Wingman."
                }
            )
        }
        reload()
    }

    fun disconnect() = action {
        stopSending()
        clearPendingConnection()
        credentials.disconnect()
        gateway.saveSettings((state.value.snapshot?.settings ?: Settings()).copy(remoteAiEnabled = false))
        state.update {
            it.copy(
                connected = false,
                connectionLocked = false,
                connectionModel = "",
                connectionProtocol = "",
                models = emptyList(),
                recommendedModel = null,
                freeLimitReached = false,
                chatError = null,
                notice = if (isHindiUi()) {
                    "प्रदाता डिस्कनेक्ट हो गया। कुंजी हर जगह से हटाने के लिए प्रदाता खाते से निरस्त करें।"
                } else {
                    "Provider disconnected. To revoke the key everywhere, revoke it at your provider."
                }
            )
        }
        reload()
    }

    fun exportWith(write: suspend (String) -> Unit) = action {
        val contents = gateway.export()
        write(contents)
        state.update {
            it.copy(
                notice = if (isHindiUi()) {
                    "निर्यात सहेजा गया। इसमें निजी डेटा शामिल है; API कुंजियाँ शामिल नहीं हैं।"
                } else {
                    "Export saved. It includes private data; credentials are excluded."
                }
            )
        }
    }

    /**
     * Step 1 of restore. [copy] materialises the picked file as an app-private temp file and returns its
     * absolute path; the engine previews it without changing anything. The temp file is removed on every
     * path except "preview succeeded and the user has not decided yet".
     */
    fun previewRestore(copy: suspend () -> String): Job? {
        val started = startPreview(copy)
        // The picked file must not vanish silently when another action (for example the
        // auto-refresh after process recreation) is still running.
        if (started == null) {
            state.update {
                it.copy(error = if (isHindiUi()) "Wingman अभी व्यस्त है। थोड़ी देर बाद फ़ाइल फिर से चुनें।"
                    else "Wingman is busy for a moment. Choose the file again in a few seconds.")
            }
        }
        return started
    }

    private fun startPreview(copy: suspend () -> String): Job? = action {
        discardPendingRestore()
        val path = try {
            copy()
        } catch (e: WingmanException) {
            throw restoreError(e)
        }
        try {
            val preview = gateway.restorePreview(path, true)
            state.update { it.copy(pendingRestore = PendingRestore(preview, path)) }
        } catch (e: CancellationException) {
            deleteTempFile(path); throw e
        } catch (e: WingmanException) {
            deleteTempFile(path); throw restoreError(e)
        } catch (e: Throwable) {
            deleteTempFile(path); throw e
        }
    }

    /** Step 2: apply exactly the previewed file (the digest is passed through), then re-sync everything. */
    fun confirmRestore(replaceProfile: Boolean) = action {
        val pending = state.value.pendingRestore ?: return@action
        val report = try {
            gateway.restore(pending.path, replaceProfile, pending.preview.digest)
        } catch (e: WingmanException) {
            discardPendingRestore(); throw restoreError(e)
        } catch (e: Throwable) {
            discardPendingRestore(); throw e
        }
        discardPendingRestore()
        val summary = report.counts.summary
        val memories = runCatching { gateway.memories(state.value.memoryQuery) }.getOrNull()
        state.update {
            it.copy(
                notice = restoredNotice(summary),
                memories = memories ?: it.memories,
                moreMemories = memories?.let { m -> m.size == 50 } ?: it.moreMemories
            )
        }
        // Restored reminders must be re-armed with the OS scheduler; refreshNow reloads state and reconciles.
        refreshNow()
    }

    /** User-facing cancel. Ignored while a confirmed restore is reading the temp file. */
    fun cancelRestore() { if (!state.value.busy) discardPendingRestore() }

    /** Unconditional cleanup for when the screen's owner goes away (ViewModel cleared). */
    fun releasePendingRestore() { discardPendingRestore() }

    private fun discardPendingRestore() {
        val pending = state.value.pendingRestore ?: return
        state.update { it.copy(pendingRestore = null) }
        deleteTempFile(pending.path)
    }

    private fun restoredNotice(s: RestoreSummary): String = if (isHindiUi()) {
        "डेटा वापस लाया गया: ${s.addedMemories} यादें, ${s.addedConversations} बातचीत, ${s.addedReminders} रिमाइंडर जोड़े गए।"
    } else {
        "Restore complete: added ${s.addedMemories} memories, ${s.addedConversations} conversations and ${s.addedReminders} reminders."
    }

    /** Maps engine failures to plain, localized messages; generic engine codes are too ambiguous to show raw. */
    private fun restoreError(e: WingmanException): WingmanException {
        val hi = isHindiUi()
        val message = when (e.code) {
            "newer_schema" -> if (hi) "यह फ़ाइल Wingman के नए संस्करण से बनी है। Wingman अपडेट करके फिर कोशिश करें। कुछ नहीं बदला।"
                else "This file was made by a newer version of Wingman. Update Wingman and try again. Nothing was changed."
            // Everything restore can reject about the file's content (including settings the app
            // refuses, which the engine reports as permission_denied) means "not restorable".
            "invalid_input", "data_error", "permission_denied" -> if (hi) "यह Wingman निर्यात फ़ाइल नहीं लगती, या ख़राब है। कुछ नहीं बदला।"
                else "This doesn’t look like a Wingman export, or the file is damaged. Nothing was changed."
            "resource_limit" -> if (hi) "यह फ़ाइल वापस लाने के लिए बहुत बड़ी है (सीमा 32 MB या 1,00,000 रिकॉर्ड)। कुछ नहीं बदला।"
                else "This file is too large to restore (limit 32 MB or 100,000 records). Nothing was changed."
            "conflict" -> if (hi) "पूर्वावलोकन के बाद फ़ाइल बदल गई। उसे दोबारा चुनें। कुछ नहीं बदला।"
                else "The file changed after you previewed it. Choose it again to preview. Nothing was changed."
            else -> return e
        }
        return WingmanException("restore_${e.code}", message)
    }

    private companion object {
        fun trimChars(source: CharArray): CharArray {
            var start = 0
            var end = source.size
            while (start < end && source[start].isWhitespace()) start++
            while (end > start && source[end - 1].isWhitespace()) end--
            return source.copyOfRange(start, end)
        }
    }
}

class WingmanViewModel(application: Application, private val saved: SavedStateHandle) : AndroidViewModel(application) {
    private val app = application as WingmanApplication
    private val repo = app.repository
    private val controller = WingmanController(
        gateway = repo,
        briefStore = app.briefDismissals,
        credentials = object : CredentialGateway {
            override suspend fun load() = withContext(Dispatchers.IO) { app.vault.load() }
            override suspend fun save(connection: ProviderConnection) = withContext(Dispatchers.IO) { app.vault.save(connection) }
            override suspend fun disconnect() = withContext(Dispatchers.IO) { app.vault.disconnect() }
        },
        savedState = object : SavedStateGateway {
            override fun getConversationId() = saved.get<String>("conversation_id")
            override fun setConversationId(id: String?) { saved["conversation_id"] = id }
            override fun getComposer() = saved.get<String>("composer").orEmpty()
            override fun setComposer(text: String) { saved["composer"] = text }
        },
        scope = viewModelScope,
        openRouterQuota = app.openRouterQuota,
        reconcileReminders = { ReminderScheduling.reconcile(app, repo) },
        showNotification = { notice, openScreen -> ReminderNotifications.show(app, notice, openScreen) },
        initialLanguage = normalizeBriefLanguage(Locale.getDefault().language)
    )
    val ui: StateFlow<WingmanState> = controller.ui
    val composer = saved.getStateFlow("composer", "")

    fun draft(text: String) = controller.draft(text)
    fun clearError() = controller.clearError()
    fun clearNotice() = controller.clearNotice()
    fun clearProposal() = controller.clearProposal()
    fun consumeOpenSettingsAfterCreate() = controller.consumeOpenSettingsAfterCreate()
    fun setOnboardingLanguage(language: String) = controller.setOnboardingLanguage(language)
    fun resetProviderSetup() = controller.resetProviderSetup()
    fun refresh() = controller.refresh()
    fun createCompanion(
        name: String,
        personality: String,
        instructions: String,
        language: String? = null,
        scheduleSelfTestReminder: Boolean = false,
        openAiSetupAfter: Boolean = false
    ) = controller.createCompanion(name, personality, instructions, language, scheduleSelfTestReminder, openAiSetupAfter)
    fun updateSettings(settings: Settings) = controller.updateSettings(settings)
    fun switchToRung0() = controller.switchToRung0()
    fun acknowledgeBrief(runId: String) = controller.acknowledgeBrief(runId)
    fun newConversation() = controller.newConversation()
    fun openConversation(id: String) = controller.openConversation(id)
    fun olderMessages() = controller.olderMessages()
    fun send() = controller.send()
    fun cancelSend() = controller.cancelSend()
    fun searchMemories(query: String) = controller.searchMemories(query)
    fun loadMoreMemories() = controller.loadMoreMemories()
    fun saveMemory(existing: Memory?, content: String, kind: String, sensitive: Boolean, pinned: Boolean, expiresAt: Long? = null) =
        controller.saveMemory(existing, content, kind, sensitive, pinned, expiresAt)
    fun deleteMemory(memory: Memory) = controller.deleteMemory(memory)
    fun proposeTask(text: String) = controller.proposeTask(text)
    fun confirmTask() = controller.confirmTask()
    fun taskState(id: String, target: String) = controller.taskState(id, target)
    fun receiveSharedText(text: String) = controller.receiveSharedText(text)
    fun dismissShareTarget() = controller.dismissShareTarget()
    fun clearShareReminderProposal() = controller.clearShareReminderProposal()
    fun runScamCheck(text: String) = controller.runScamCheck(text)
    fun saveSharedAsMemory(text: String) = controller.saveSharedAsMemory(text)
    fun proposeSharedReminder(text: String) = controller.proposeSharedReminder(text)
    fun confirmSharedReminder() = controller.confirmSharedReminder()
    fun acceptTask(id: String) = controller.acceptTask(id)
    fun reopenTask(id: String, note: String) = controller.reopenTask(id, note)
    fun checkDue() = controller.checkDue()
    fun discover(protocol: String, endpoint: String, key: String, consent: Boolean) =
        controller.discover(protocol, endpoint, key, consent)
    fun discover(protocol: String, endpoint: String, keyChars: CharArray, consent: Boolean) =
        controller.discover(protocol, endpoint, keyChars, consent)
    fun connect(model: ModelChoice) = controller.connect(model)
    fun disconnect() = controller.disconnect()
    fun exportTo(uri: Uri) = controller.exportWith { contents ->
        withContext(Dispatchers.IO) {
            app.contentResolver.openOutputStream(uri, "wt")?.use { stream ->
                stream.write(contents.toByteArray(Charsets.UTF_8)); stream.flush()
            } ?: throw WingmanException("export_failed", "The selected destination could not be opened.")
        }
    }
    fun restoreFrom(uri: Uri) {
        controller.previewRestore {
            withContext(Dispatchers.IO) {
                // Leftovers from a process that died mid-restore; never touch anything but our own prefix.
                sweepRestoreTemp()
                val target = java.io.File.createTempFile(RESTORE_TEMP_PREFIX, ".json", app.cacheDir)
                try {
                    val input = app.contentResolver.openInputStream(uri)
                        ?: throw WingmanException("invalid_input", "The selected file could not be opened.")
                    input.use { src ->
                        target.outputStream().use { out ->
                            val buffer = ByteArray(64 * 1024)
                            var total = 0L
                            while (true) {
                                val n = src.read(buffer)
                                if (n < 0) break
                                total += n
                                if (total > MAX_RESTORE_BYTES) throw WingmanException("resource_limit", "The file is too large.")
                                out.write(buffer, 0, n)
                            }
                        }
                    }
                    target.absolutePath
                } catch (e: Throwable) {
                    target.delete()
                    if (e is WingmanException || e is CancellationException) throw e
                    throw WingmanException("invalid_input", "The selected file could not be read.")
                }
            }
        }
    }
    fun confirmRestore(replaceProfile: Boolean) = controller.confirmRestore(replaceProfile)
    fun cancelRestore() = controller.cancelRestore()

    init {
        // A plaintext copy of an export must never outlive the dialog it was made for, even if the
        // process died while the dialog was open.
        sweepRestoreTemp()
    }

    override fun onCleared() {
        controller.releasePendingRestore()
        super.onCleared()
    }

    private fun sweepRestoreTemp() {
        app.cacheDir.listFiles { f -> f.name.startsWith(RESTORE_TEMP_PREFIX) }?.forEach { it.delete() }
    }

    private companion object {
        const val RESTORE_TEMP_PREFIX = "wingman-restore-"
        const val MAX_RESTORE_BYTES = 32L * 1024 * 1024
    }
}
