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
    val activity: List<ActivityEvent> = emptyList(),
    val connected: Boolean = false, val connectionLocked: Boolean = false, val connectionModel: String = "", val connectionProtocol: String = "",
    val models: List<ModelChoice> = emptyList(), val discovering: Boolean = false
)

class WingmanViewModel(application: Application, private val saved: SavedStateHandle) : AndroidViewModel(application) {
    private val app = application as WingmanApplication
    private val repo = app.repository
    private val state = MutableStateFlow(WingmanState())
    val ui: StateFlow<WingmanState> = state.asStateFlow()
    val composer = saved.getStateFlow("composer", "")
    private var searchJob: Job? = null
    private var sendJob: Job? = null
    private var discoveryJob: Job? = null
    private var activeHandle: String? = null
    private var pendingConnection: ProviderConnection? = null

    init { refresh() }
    fun draft(text: String) { saved["composer"] = text }
    fun clearError() { state.update { it.copy(error = null) } }
    fun clearNotice() { state.update { it.copy(notice = null) } }
    fun clearProposal() { state.update { it.copy(proposal = null) } }
    fun resetProviderSetup() {
        discoveryJob?.cancel()
        pendingConnection = null
        state.update { it.copy(models = emptyList(), discovering = false) }
    }

    private fun safeError(error: Throwable): String = when (error) {
        is WingmanException -> (error.message ?: "The action could not be completed.") +
            (error.retryAfterSeconds?.takeIf { it > 0 }?.let { " Try again in " + it + " seconds." } ?: "")
        is LinkageError -> "The native engine could not load. Reinstall a verified Wingman build."
        else -> "Wingman couldn’t confirm the result. Refresh before trying again."
    }
    private fun action(block: suspend () -> Unit) {
        if (state.value.busy) return
        viewModelScope.launch {
            state.update { it.copy(busy = true, error = null) }
            try { block() }
            catch (e: CancellationException) { throw e }
            catch (e: Throwable) { state.update { it.copy(error = safeError(e)) } }
            finally { state.update { it.copy(busy = false, loading = false) } }
        }
    }
    fun refresh() = action {
        val snapshot = repo.snapshot()
        val tasks = repo.tasks()
        val activity = repo.activity()
        state.update { it.copy(snapshot = snapshot, tasks = tasks, activity = activity, loading = false) }
        state.update { it.copy(connectionLocked = false) }
        val connection = try { withContext(Dispatchers.IO) { app.vault.load() } }
        catch (_: Exception) {
            state.update { it.copy(connectionLocked = true, error = "The encrypted connection could not be unlocked. Reset it in Settings, then reconnect your provider.") }
            null
        }
        state.update { it.copy(connected = connection != null, connectionModel = connection?.model.orEmpty(),
            connectionProtocol = connection?.protocol.orEmpty()) }
        val current = saved.get<String>("conversation_id")
        if (current != null && snapshot.conversations.any { it.id == current }) {
            val messages = repo.messages(current)
            state.update { it.copy(conversationId = current, messages = messages) }
        }
        ReminderScheduling.reconcile(app, repo)
    }
    private suspend fun reload() {
        val snapshot = repo.snapshot()
        val tasks = repo.tasks()
        val activity = repo.activity()
        state.update { it.copy(snapshot = snapshot, tasks = tasks, activity = activity) }
        ReminderScheduling.reconcile(app, repo)
    }
    fun createCompanion(name: String, personality: String, instructions: String) = action {
        repo.saveCompanion(name.trim(), personality.trim(), instructions.trim(), state.value.snapshot?.companion?.version)
        val current = state.value.snapshot?.settings ?: Settings()
        if (state.value.snapshot?.companion == null) repo.saveSettings(current.copy(timezone = ZoneId.systemDefault().id))
        reload()
        state.update { it.copy(notice = "Companion saved.") }
    }
    fun updateSettings(settings: Settings) = action {
        if (!settings.remoteAiEnabled) stopSending()
        repo.saveSettings(settings.copy(shareSensitive = false))
        reload()
    }
    fun newConversation() = action {
        if (state.value.sending) return@action
        val conversation = repo.createConversation("A new conversation")
        saved["conversation_id"] = conversation.id
        state.update { it.copy(conversationId = conversation.id, messages = emptyList()) }
        reload()
    }
    fun openConversation(id: String) = action {
        if (state.value.sending) return@action
        val messages = repo.messages(id)
        saved["conversation_id"] = id
        state.update { it.copy(conversationId = id, messages = messages) }
    }
    fun olderMessages() = action {
        val current = state.value
        val id = current.conversationId ?: return@action
        val before = current.messages.firstOrNull()?.sequence ?: return@action
        val older = repo.messages(id, before)
        state.update { it.copy(messages = (older + it.messages).distinctBy(ChatMessage::id),
            notice = if (older.isEmpty()) "You’re at the start of this conversation." else null) }
    }
    fun send() {
        if (state.value.sending || state.value.busy) return
        val prompt = composer.value.trim()
        if (prompt.isBlank()) return
        if (prompt.length > 32_000) {
            state.update { it.copy(error = "Keep this message below 32,000 characters.") }; return
        }
        if (state.value.snapshot?.settings?.remoteAiEnabled != true) {
            state.update { it.copy(error = "Enable cloud AI in Settings and connect a provider before sending a message.") }; return
        }
        sendJob = viewModelScope.launch {
            var terminalObserved = false
            state.update { it.copy(sending = true, streamingText = "", error = null) }
            try {
                val connection = withContext(Dispatchers.IO) { app.vault.load() }
                    ?: throw WingmanException("connection_required", "Connect your AI provider in Settings first.")
                val id = state.value.conversationId ?: repo.createConversation(prompt.take(60)).id.also {
                    saved["conversation_id"] = it; state.update { s -> s.copy(conversationId = it) }
                }
                val handle = repo.send(connection.requestJson(), id, prompt)
                activeHandle = handle
                draft("")
                val messages = repo.messages(id)
                state.update { it.copy(messages = messages) }
                var done = false
                val started = Instant.now()
                while (!done) {
                    val batch = repo.poll(handle)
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
                        repo.cancel(handle)
                        throw WingmanException("timeout", "The response took too long and was stopped. You can try again.")
                    }
                    if (!done) delay(80)
                }
                val finalMessages = repo.messages(id)
                state.update { it.copy(messages = finalMessages) }
                reload()
            } catch (cancelled: CancellationException) {
                throw cancelled
            } catch (e: Throwable) {
                state.update { it.copy(error = safeError(e)) }
            } finally {
                activeHandle?.let { handle -> withContext(kotlinx.coroutines.NonCancellable) {
                    runCatching { repo.cancel(handle) }
                    if (!terminalObserved) {
                        // Drain the cancellation receipt before displaying the persisted interrupted result.
                        // This is bounded cleanup, never a second generation request.
                        kotlinx.coroutines.withTimeoutOrNull(4000) {
                            var finished = false
                            while (!finished) {
                                finished = runCatching { repo.poll(handle).done }.getOrDefault(true)
                                if (!finished) delay(80)
                            }
                        }
                    }
                } }
                activeHandle = null
                state.update { it.copy(sending = false, streamingText = "") }
                val id = state.value.conversationId
                if (id != null) withContext(kotlinx.coroutines.NonCancellable) {
                    runCatching { repo.messages(id) }.onSuccess { messages -> state.update { it.copy(messages = messages) } }
                }
            }
        }
    }
    private suspend fun stopSending() {
        activeHandle?.let { repo.cancel(it) }
        sendJob?.cancel()
    }
    fun cancelSend() { viewModelScope.launch { stopSending() } }

    fun searchMemories(query: String) {
        state.update { it.copy(memoryQuery = query) }
        searchJob?.cancel()
        searchJob = viewModelScope.launch {
            delay(180)
            try {
                val memories = repo.memories(query)
                state.update { it.copy(memories = memories, moreMemories = memories.size == 50) }
            } catch (e: CancellationException) { throw e }
            catch (e: Exception) { state.update { it.copy(error = safeError(e)) } }
        }
    }
    fun loadMoreMemories() = action {
        val query = state.value.memoryQuery
        val memories = repo.memories(query, state.value.memories.size)
        state.update { if (it.memoryQuery != query) it else it.copy(
            memories = (it.memories + memories).distinctBy(Memory::id), moreMemories = memories.size == 50) }
    }
    fun saveMemory(existing: Memory?, content: String, kind: String, sensitive: Boolean, pinned: Boolean, expiresAt: Long? = null) = action {
        searchJob?.cancel()
        val json = existing?.saveJson() ?: JSONObject().put("source", "user").put("confidence", 1.0)
            .put("confirmed", true).put("archived", false)
        json.put("content", content.trim()).put("kind", kind).put("sensitive", sensitive)
            .put("pinned", pinned).put("expires_at", expiresAt ?: JSONObject.NULL)
        repo.saveMemory(json)
        val query = state.value.memoryQuery
        val memories = repo.memories(query)
        state.update { if (it.memoryQuery != query) it.copy(notice = "Memory saved.",
            memorySaveReceipt = it.memorySaveReceipt + 1) else
            it.copy(memories = memories, moreMemories = memories.size == 50, notice = "Memory saved.",
                memorySaveReceipt = it.memorySaveReceipt + 1) }
        reload()
    }
    fun deleteMemory(memory: Memory) = action {
        searchJob?.cancel()
        repo.deleteMemory(memory)
        val query = state.value.memoryQuery
        val memories = repo.memories(query)
        state.update { if (it.memoryQuery != query) it.copy(notice = "Memory deleted from this device.") else
            it.copy(memories = memories, moreMemories = memories.size == 50, notice = "Memory deleted from this device.") }
        reload()
    }
    fun proposeTask(text: String) = action {
        val zone = state.value.snapshot?.settings?.timezone ?: ZoneId.systemDefault().id
        val proposal = repo.proposeTask(text, zone)
        state.update { it.copy(proposal = proposal) }
    }
    fun confirmTask() = action {
        state.value.proposal?.let { repo.confirmTask(it) }
        state.update { it.copy(proposal = null, notice = "Reminder saved. Device timing may vary with battery restrictions.") }
        reload()
    }
    fun taskState(id: String, target: String) = action { repo.setTaskState(id, target); reload() }
    fun checkDue() = action {
        repo.runDue(Instant.now().epochSecond).filter { it.eligible }.forEach {
            repo.acknowledgeNotice(it.id, ReminderNotifications.show(app, it))
        }
        reload()
        state.update { it.copy(notice = "Reminder activity is up to date.") }
    }
    fun discover(protocol: String, endpoint: String, key: String, consent: Boolean) {
        if (state.value.discovering || state.value.busy) return
        if (!consent) { state.update { it.copy(error = "Confirm the provider connection and data-sharing explanation first.") }; return }
        if (key.isBlank()) { state.update { it.copy(error = "Enter your API key. It stays encrypted on this device.") }; return }
        discoveryJob = viewModelScope.launch {
            state.update { it.copy(discovering = true, models = emptyList(), error = null) }
            try {
                val config = ProviderConnection(protocol, endpoint.trim(), "", key.trim())
                val models = repo.discover(config.requestJson())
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
        withContext(Dispatchers.IO) { app.vault.save(connection) }
        val settings = state.value.snapshot?.settings ?: Settings()
        repo.saveSettings(settings.copy(remoteAiEnabled = true))
        pendingConnection = null
        state.update { it.copy(connected = true, connectionLocked = false, connectionModel = model.id,
            connectionProtocol = connection.protocol, models = emptyList(), notice = "Your provider is connected. Your companion and memories stay in Wingman.") }
        reload()
    }
    fun disconnect() = action {
        stopSending()
        withContext(Dispatchers.IO) { app.vault.disconnect() }
        pendingConnection = null
        repo.saveSettings((state.value.snapshot?.settings ?: Settings()).copy(remoteAiEnabled = false))
        state.update { it.copy(connected = false, connectionLocked = false, connectionModel = "", connectionProtocol = "",
            models = emptyList(), notice = "Provider disconnected. To revoke the key everywhere, revoke it at your provider.") }
        reload()
    }
    fun exportTo(uri: Uri) = action {
        val contents = repo.export()
        withContext(Dispatchers.IO) {
            app.contentResolver.openOutputStream(uri, "wt")?.use { stream ->
                stream.write(contents.toByteArray(Charsets.UTF_8)); stream.flush()
            } ?: throw WingmanException("export_failed", "The selected destination could not be opened.")
        }
        state.update { it.copy(notice = "Export saved. It includes private data; credentials are excluded.") }
    }
}
