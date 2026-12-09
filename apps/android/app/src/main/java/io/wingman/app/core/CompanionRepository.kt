package io.wingman.app.core

import android.content.Context
import androidx.core.content.edit
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.withContext
import org.json.JSONArray
import org.json.JSONObject

interface CompanionGateway {
    suspend fun snapshot(): Snapshot
    suspend fun saveCompanion(name: String, personality: String, instructions: String, version: Long?): CompanionProfile
    suspend fun memories(query: String = "", offset: Int = 0): List<Memory>
    suspend fun saveMemory(json: JSONObject): Memory
    suspend fun deleteMemory(memory: Memory)
    suspend fun export(): String
    suspend fun restorePreview(importPath: String, replaceProfile: Boolean): RestorePreview =
        throw UnsupportedOperationException("restorePreview not implemented")
    suspend fun restore(importPath: String, replaceProfile: Boolean, digest: String): RestoreReport =
        throw UnsupportedOperationException("restore not implemented")
    suspend fun createConversation(title: String): Conversation
    suspend fun messages(id: String, before: Long = 0): List<ChatMessage>
    suspend fun tasks(): List<CompanionTask>
    suspend fun proposeTask(text: String, zone: String): TaskProposal
    suspend fun confirmTask(proposal: TaskProposal): CompanionTask
    suspend fun setTaskState(id: String, state: String): CompanionTask
    suspend fun runDue(now: Long): List<Notice>
    suspend fun acknowledgeNotice(id: String, outcome: String)
    suspend fun recordNotificationOutcome(id: String, outcome: String, blockedReason: String?, deliveredAt: Long) {
        acknowledgeNotice(id, outcome)
    }
    suspend fun reminderHealth(): ReminderHealthSummary = ReminderHealthSummary()
    suspend fun redactedDiagnostics(): RedactedDiagnosticsSummary? = null
    suspend fun syncBriefTask(now: Long): CompanionTask?
    suspend fun latestBrief(): DailyBrief?
    suspend fun activity(): List<ActivityEvent>
    suspend fun saveSettings(settings: Settings): Settings
    suspend fun discover(config: String): List<ModelChoice>
    /** [routeState] is the persisted OpenRouter quota (see [OpenRouterQuotaStatus.routeStateJson]). */
    suspend fun send(config: String, conversationId: String, prompt: String, routeState: String = "{}"): SendStart
    suspend fun poll(handle: String): StreamBatch
    suspend fun cancel(handle: String)
    suspend fun scamCheck(text: String, language: String): ScamCheckResult =
        throw UnsupportedOperationException("scamCheck not implemented")
    suspend fun needsYouQueue(): List<NeedsYouItem> = emptyList()
    suspend fun acceptTask(id: String): CompanionTask =
        throw UnsupportedOperationException("acceptTask not implemented")
    suspend fun reopenTask(id: String, note: String): CompanionTask =
        throw UnsupportedOperationException("reopenTask not implemented")
    suspend fun checkActionPolicy(requestJson: JSONObject): ActionPolicyEvaluation =
        throw UnsupportedOperationException("checkActionPolicy not implemented")
}

interface BriefDismissalStore {
    fun acknowledgedIds(): Set<String>
    fun markAcknowledged(runId: String)
}

class SharedPrefsBriefDismissalStore(context: Context) : BriefDismissalStore {
    private val prefs = context.getSharedPreferences("wingman_brief_ui_v1", Context.MODE_PRIVATE)

    @Synchronized
    override fun acknowledgedIds(): Set<String> {
        val raw = prefs.getString(KEY_RUN_IDS, null) ?: return emptySet()
        return runCatching {
            val array = JSONArray(raw)
            buildSet {
                for (i in 0 until array.length()) {
                    array.optString(i).takeIf { it.isNotBlank() }?.let(::add)
                }
            }
        }.getOrDefault(emptySet())
    }

    @Synchronized
    override fun markAcknowledged(runId: String) {
        if (runId.isBlank()) return
        val current = runCatching {
            val array = JSONArray(prefs.getString(KEY_RUN_IDS, "[]"))
            (0 until array.length()).mapNotNull { array.optString(it).takeIf(String::isNotBlank) }
        }.getOrDefault(emptyList())
        val updated = (current.filterNot { it == runId } + runId).takeLast(MAX_RETAINED_IDS)
        prefs.edit { putString(KEY_RUN_IDS, JSONArray(updated).toString()) }
    }

    private companion object {
        const val KEY_RUN_IDS = "acknowledged_run_ids"
        const val MAX_RETAINED_IDS = 32
    }
}

/** All canonical user data lives in Rust/SQLite, not a second Kotlin persistence model. */
class CompanionRepository(context: Context) : CompanionGateway {
    val databasePath: String = context.noBackupFilesDir.resolve("wingman.sqlite3").absolutePath
    private val io = Dispatchers.IO.limitedParallelism(4)
    private suspend fun <T> call(block: () -> T): T = withContext(io) { block() }
    override suspend fun snapshot() = call { Snapshot.from(Envelope.obj(NativeCore.nativeSnapshot(databasePath))) }
    override suspend fun saveCompanion(name: String, personality: String, instructions: String, version: Long?) = call {
        val json = JSONObject().put("name", name).put("personality", personality).put("instructions", instructions)
        version?.let { json.put("expected_version", it) }
        CompanionProfile.from(Envelope.obj(NativeCore.nativeSaveCompanion(databasePath, json.toString())))
    }
    override suspend fun memories(query: String, offset: Int) = call {
        Envelope.array(NativeCore.nativeMemories(databasePath, query, 50, offset)).records(Memory::from)
    }
    override suspend fun saveMemory(json: JSONObject) = call {
        Memory.from(Envelope.obj(NativeCore.nativeSaveMemory(databasePath, json.toString())))
    }
    override suspend fun deleteMemory(memory: Memory) = call {
        Envelope.value(NativeCore.nativeDeleteMemory(databasePath, memory.id, memory.version)); Unit
    }
    // Compact on purpose: pretty-printing can push a valid export past the size restore accepts.
    override suspend fun export() = call { Envelope.obj(NativeCore.nativeExport(databasePath)).toString() }
    override suspend fun restorePreview(importPath: String, replaceProfile: Boolean) = call {
        RestorePreview.from(Envelope.obj(NativeCore.nativeRestorePreview(databasePath, importPath, replaceProfile)))
    }
    override suspend fun restore(importPath: String, replaceProfile: Boolean, digest: String) = call {
        RestoreReport.from(Envelope.obj(NativeCore.nativeRestore(databasePath, importPath, replaceProfile, digest)))
    }
    override suspend fun createConversation(title: String) = call {
        Conversation.from(Envelope.obj(NativeCore.nativeCreateConversation(databasePath, title)))
    }
    override suspend fun messages(id: String, before: Long) = call {
        Envelope.array(NativeCore.nativeMessages(databasePath, id, before, 50)).records(ChatMessage::from)
    }
    override suspend fun tasks() = call { Envelope.array(NativeCore.nativeTasks(databasePath)).records(CompanionTask::from) }
    override suspend fun proposeTask(text: String, zone: String) = call {
        TaskProposal.from(Envelope.obj(NativeCore.nativeProposeTask(databasePath, text, zone)))
    }
    override suspend fun confirmTask(proposal: TaskProposal) = call {
        CompanionTask.from(Envelope.obj(NativeCore.nativeSaveTask(databasePath, proposal.json)))
    }
    override suspend fun setTaskState(id: String, state: String) = call {
        CompanionTask.from(Envelope.obj(NativeCore.nativeSetTaskState(databasePath, id, state)))
    }
    override suspend fun runDue(now: Long) = call {
        Envelope.array(NativeCore.nativeRunDue(databasePath, now)).records(Notice::from)
    }
    override suspend fun acknowledgeNotice(id: String, outcome: String) = call {
        Envelope.value(NativeCore.nativeAcknowledgeNotification(databasePath, id, outcome)); Unit
    }
    override suspend fun recordNotificationOutcome(id: String, outcome: String, blockedReason: String?, deliveredAt: Long) = call {
        Envelope.value(NativeCore.nativeRecordNotificationOutcome(
            databasePath,
            id,
            outcome,
            blockedReason.orEmpty(),
            deliveredAt
        )); Unit
    }
    override suspend fun reminderHealth() = call {
        ReminderHealthSummary.from(Envelope.obj(NativeCore.nativeReminderHealth(databasePath)))
    }
    override suspend fun redactedDiagnostics() = call {
        RedactedDiagnosticsSummary.from(Envelope.obj(NativeCore.nativeRedactedDiagnostics(databasePath)))
    }
    override suspend fun syncBriefTask(now: Long) = call {
        Envelope.objOrNull(NativeCore.nativeSyncBriefTask(databasePath, now))?.let(CompanionTask::from)
    }
    override suspend fun latestBrief() = call {
        Envelope.objOrNull(NativeCore.nativeLatestBrief(databasePath))?.let(DailyBrief::from)
    }
    override suspend fun activity() = call { Envelope.array(NativeCore.nativeActivity(databasePath, 100)).records(ActivityEvent::from) }
    override suspend fun saveSettings(settings: Settings) = call {
        Settings.from(Envelope.obj(NativeCore.nativeSaveSettings(databasePath, settings.json().toString())))
    }
    override suspend fun discover(config: String) = call {
        Envelope.array(NativeCore.nativeDiscover(config)).records(ModelChoice::from)
    }
    override suspend fun send(config: String, conversationId: String, prompt: String, routeState: String) = call {
        val j = Envelope.obj(NativeCore.nativeSend(databasePath, config, conversationId, prompt, routeState))
        SendStart(j.getString("handle"), j.getString("rung"))
    }
    override suspend fun poll(handle: String) = call {
        val j = Envelope.obj(NativeCore.nativePoll(handle))
        StreamBatch(j.getJSONArray("events").records { it }, j.getBoolean("done"))
    }
    override suspend fun cancel(handle: String) = call { Envelope.value(NativeCore.nativeCancel(handle)); Unit }
    override suspend fun scamCheck(text: String, language: String) = call {
        ScamCheckResult.from(Envelope.obj(NativeCore.nativeScamCheck(text, language)))
    }
    override suspend fun needsYouQueue() = call {
        Envelope.array(NativeCore.nativeNeedsYouQueue(databasePath)).records(NeedsYouItem::from)
    }
    override suspend fun acceptTask(id: String) = call {
        CompanionTask.from(Envelope.obj(NativeCore.nativeAcceptTask(databasePath, id)))
    }
    override suspend fun reopenTask(id: String, note: String) = call {
        CompanionTask.from(Envelope.obj(NativeCore.nativeReopenTask(databasePath, id, note)))
    }
    override suspend fun checkActionPolicy(requestJson: JSONObject) = call {
        ActionPolicyEvaluation.from(Envelope.obj(NativeCore.nativeCheckActionPolicy(requestJson.toString())))
    }
}
