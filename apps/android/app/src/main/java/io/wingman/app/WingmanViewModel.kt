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
    val connected: Boolean = false, val connectionLocked: Boolean = false, val connectionModel: String = "", val connectionProtocol: String = "",
    val models: List<ModelChoice> = emptyList(), val discovering: Boolean = false
) {
    val activeBrief: DailyBrief?
        get() = latestBrief?.takeIf { it.runId !in acknowledgedBriefIds }
    val activeReminderCount: Int
        get() = tasks.count { it.action != "brief" && it.state !in setOf("completed", "failed", "cancelled") }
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
    private val reconcileReminders: suspend () -> Unit = {},
    private val showNotification: (Notice, String) -> String = { _, _ -> "permission_denied" },
    private val defaultZoneId: () -> String = { ZoneId.systemDefault().id },
    private val clock: () -> Long = { Instant.now().epochSecond },
    autoRefresh: Boolean = true
) {
    private val state = MutableStateFlow(WingmanState(acknowledgedBriefIds = briefStore.acknowledgedIds()))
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
    fun clearError() { state.update { it.copy(error = null) } }
    fun clearNotice() { state.update { it.copy(notice = null) } }
    fun clearProposal() { state.update { it.copy(proposal = null) } }
    fun resetProviderSetup() {
        discoveryJob?.cancel()
        pendingConnection = null
        state.update { it.copy(models = emptyList(), discovering = false) }
    }

    fun acknowledgeBrief(runId: String) {
        briefStore.markAcknowledged(runId)
        state.update { it.copy(acknowledgedBriefIds = it.acknowledgedBriefIds + runId) }
    }

    private fun safeError(error: Throwable): String = when (error) {
        is WingmanException -> (error.message ?: "The action could not be completed.") +
            (error.retryAfterSeconds?.takeIf { it > 0 }?.let { " Try again in " + it + " seconds." } ?: "")
        is LinkageError -> "The native engine could not load. Reinstall a verified Wingman build."
        else -> "Wingman couldn’t confirm the result. Refresh before trying again."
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
        gateway.syncBriefTask(clock())
        val snapshot = gateway.snapshot()
        val tasks = gateway.tasks()
        val activity = gateway.activity()
        val latestBrief = gateway.latestBrief()
        val acknowledged = briefStore.acknowledgedIds()
        state.update {
            it.copy(
                snapshot = snapshot, tasks = tasks, activity = activity,
                latestBrief = latestBrief, acknowledgedBriefIds = acknowledged,
                loading = false, connectionLocked = false
            )
        }
        val connection = try { credentials.load() }
        catch (_: Exception) {
            state.update { it.copy(connectionLocked = true, error = "The encrypted connection could not be unlocked. Reset it in Settings, then reconnect your provider.") }
            null
        }
        state.update { it.copy(connected = connection != null, connectionModel = connection?.model.orEmpty(),
            connectionProtocol = connection?.protocol.orEmpty()) }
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
        state.update {
            it.copy(
                snapshot = snapshot, tasks = tasks, activity = activity,
                latestBrief = latestBrief, acknowledgedBriefIds = briefStore.acknowledgedIds()
            )
        }
        reconcileReminders()
    }

    fun createCompanion(name: String, personality: String, instructions: String) = action {
        gateway.saveCompanion(name.trim(), personality.trim(), instructions.trim(), state.value.snapshot?.companion?.version)
        val current = state.value.snapshot?.settings ?: Settings()
        if (state.value.snapshot?.companion == null) gateway.saveSettings(current.copy(timezone = defaultZoneId()))
        reload()
        state.update { it.copy(notice = "Companion saved.") }
    }

    fun updateSettings(settings: Settings) = action { updateSettingsNow(settings) }

    suspend fun updateSettingsNow(settings: Settings) {
        if (!settings.remoteAiEnabled) stopSending()
        gateway.saveSettings(settings.copy(shareSensitive = false))
        gateway.syncBriefTask(clock())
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
        state.update { it.copy(messages = (older + it.messages).distinctBy(ChatMessage::id),
            notice = if (older.isEmpty()) "You’re at the start of this conversation." else null) }
    }

    fun send() {
        if (state.value.sending || state.value.busy) return
        val prompt = savedState.getComposer().trim()
        if (prompt.isBlank()) return
        if (prompt.length > 32_000) {
            state.update { it.copy(error = "Keep this message below 32,000 characters.") }; return
        }
        if (state.value.snapshot?.settings?.remoteAiEnabled != true) {
            state.update { it.copy(error = "Enable cloud AI in Settings and connect a provider before sending a message.") }; return
        }
        sendJob = scope.launch {
            var terminalObserved = false
            state.update { it.copy(sending = true, streamingText = "", error = null) }
            try {
                val connection = credentials.load()
                    ?: throw WingmanException("connection_required", "Connect your AI provider in Settings first.")
                val id = state.value.conversationId ?: gateway.createConversation(prompt.take(60)).id.also {
                    savedState.setConversationId(it); state.update { s -> s.copy(conversationId = it) }
                }
                val handle = gateway.send(connection.requestJson(), id, prompt)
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
                            "error" -> state.update { it.copy(error = event.optString("message", "The response was interrupted.") +
                                event.optLong("retry_after_seconds").takeIf { seconds -> seconds > 0 }?.let { seconds ->
                                    " Try again in " + seconds + " seconds."
                                }.orEmpty()) }
                            "done", "usage" -> Unit
                            else -> throw WingmanException("invalid_response", "An unsupported stream event was received.")
                        }
                    }
                    done = batch.done
                    terminalObserved = done
                    if (!done && java.time.Duration.between(started, Instant.now()).seconds > 180) {
                        gateway.cancel(handle)
                        throw WingmanException("timeout", "The response took too long and was stopped. You can try again.")
                    }
                    if (!done) delay(80)
                }
                val finalMessages = gateway.messages(id)
                state.update { it.copy(messages = finalMessages) }
                reload()
            } catch (cancelled: CancellationException) {
                throw cancelled
            } catch (e: Throwable) {
                state.update { it.copy(error = safeError(e)) }
            } finally {
                activeHandle?.let { handle -> withContext(kotlinx.coroutines.NonCancellable) {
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
                } }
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
        state.update { if (it.memoryQuery != query) it else it.copy(
            memories = (it.memories + memories).distinctBy(Memory::id), moreMemories = memories.size == 50) }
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
        state.update { if (it.memoryQuery != query) it.copy(notice = "Memory saved.",
            memorySaveReceipt = it.memorySaveReceipt + 1) else
            it.copy(memories = memories, moreMemories = memories.size == 50, notice = "Memory saved.",
                memorySaveReceipt = it.memorySaveReceipt + 1) }
        reload()
    }

    fun deleteMemory(memory: Memory) = action {
        searchJob?.cancel()
        gateway.deleteMemory(memory)
        val query = state.value.memoryQuery
        val memories = gateway.memories(query)
        state.update { if (it.memoryQuery != query) it.copy(notice = "Memory deleted from this device.") else
            it.copy(memories = memories, moreMemories = memories.size == 50, notice = "Memory deleted from this device.") }
        reload()
    }

    fun proposeTask(text: String) = action {
        val zone = state.value.snapshot?.settings?.timezone ?: defaultZoneId()
        val proposal = gateway.proposeTask(text, zone)
        state.update { it.copy(proposal = proposal) }
    }

    fun confirmTask() = action {
        state.value.proposal?.let { gateway.confirmTask(it) }
        state.update { it.copy(proposal = null, notice = "Reminder saved. Device timing may vary with battery restrictions.") }
        reload()
    }

    fun taskState(id: String, target: String) = action { gateway.setTaskState(id, target); reload() }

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
        state.update { it.copy(notice = "Reminder activity is up to date.") }
    }

    fun discover(protocol: String, endpoint: String, key: String, consent: Boolean) {
        if (state.value.discovering || state.value.busy) return
        if (!consent) { state.update { it.copy(error = "Confirm the provider connection and data-sharing explanation first.") }; return }
        if (key.isBlank()) { state.update { it.copy(error = "Enter your API key. It stays encrypted on this device.") }; return }
        discoveryJob = scope.launch {
            state.update { it.copy(discovering = true, models = emptyList(), error = null) }
            try {
                val config = ProviderConnection(protocol, endpoint.trim(), "", key.trim())
                val models = gateway.discover(config.requestJson())
                pendingConnection = config
                state.update { it.copy(models = models) }
                if (models.none { it.price == "verified_zero" && it.text && it.streaming }) {
                    state.update { it.copy(notice = "Connection checked. No eligible zero-price streaming model is available; paid and unknown-price models remain blocked.") }
                }
            } catch (e: CancellationException) { throw e }
            catch (e: Throwable) { state.update { it.copy(error = safeError(e)) } }
            finally { state.update { it.copy(discovering = false) } }
        }
    }

    fun connect(model: ModelChoice) = action {
        require(model.price == "verified_zero" && model.text && model.streaming)
        val pending = pendingConnection ?: throw WingmanException("validate_again", "Validate your connection again.")
        val json = JSONObject(pending.requestJson()).put("model", model.id)
        val connection = ProviderConnection(json.getString("protocol"), json.getString("endpoint"),
            model.id, json.getString("api_key"))
        credentials.save(connection)
        val settings = state.value.snapshot?.settings ?: Settings()
        gateway.saveSettings(settings.copy(remoteAiEnabled = true))
        pendingConnection = null
        state.update { it.copy(connected = true, connectionLocked = false, connectionModel = model.id,
            connectionProtocol = connection.protocol, models = emptyList(), notice = "Your provider is connected. Your companion and memories stay in Wingman.") }
        reload()
    }

    fun disconnect() = action {
        stopSending()
        credentials.disconnect()
        pendingConnection = null
        gateway.saveSettings((state.value.snapshot?.settings ?: Settings()).copy(remoteAiEnabled = false))
        state.update { it.copy(connected = false, connectionLocked = false, connectionModel = "", connectionProtocol = "",
            models = emptyList(), notice = "Provider disconnected. To revoke the key everywhere, revoke it at your provider.") }
        reload()
    }

    fun exportWith(write: suspend (String) -> Unit) = action {
        val contents = gateway.export()
        write(contents)
        state.update { it.copy(notice = "Export saved. It includes private data; credentials are excluded.") }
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
        reconcileReminders = { ReminderScheduling.reconcile(app, repo) },
        showNotification = { notice, openScreen -> ReminderNotifications.show(app, notice, openScreen) }
    )
    val ui: StateFlow<WingmanState> = controller.ui
    val composer = saved.getStateFlow("composer", "")

    fun draft(text: String) = controller.draft(text)
    fun clearError() = controller.clearError()
    fun clearNotice() = controller.clearNotice()
    fun clearProposal() = controller.clearProposal()
    fun resetProviderSetup() = controller.resetProviderSetup()
    fun refresh() = controller.refresh()
    fun createCompanion(name: String, personality: String, instructions: String) =
        controller.createCompanion(name, personality, instructions)
    fun updateSettings(settings: Settings) = controller.updateSettings(settings)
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
    fun checkDue() = controller.checkDue()
    fun discover(protocol: String, endpoint: String, key: String, consent: Boolean) =
        controller.discover(protocol, endpoint, key, consent)
    fun connect(model: ModelChoice) = controller.connect(model)
    fun disconnect() = controller.disconnect()
    fun exportTo(uri: Uri) = controller.exportWith { contents ->
        withContext(Dispatchers.IO) {
            app.contentResolver.openOutputStream(uri, "wt")?.use { stream ->
                stream.write(contents.toByteArray(Charsets.UTF_8)); stream.flush()
            } ?: throw WingmanException("export_failed", "The selected destination could not be opened.")
        }
    }
}
