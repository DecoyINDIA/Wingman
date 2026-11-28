package io.wingman.app.core

import android.content.Context
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.withContext
import org.json.JSONObject

/** All canonical user data lives in Rust/SQLite, not a second Kotlin persistence model. */
class CompanionRepository(context: Context) {
    val databasePath: String = context.noBackupFilesDir.resolve("wingman.sqlite3").absolutePath
    private val io = Dispatchers.IO.limitedParallelism(4)
    private suspend fun <T> call(block: () -> T): T = withContext(io) { block() }
    suspend fun snapshot() = call { Snapshot.from(Envelope.obj(NativeCore.nativeSnapshot(databasePath))) }
    suspend fun saveCompanion(name: String, personality: String, instructions: String, version: Long?) = call {
        val json = JSONObject().put("name", name).put("personality", personality).put("instructions", instructions)
        version?.let { json.put("expected_version", it) }
        CompanionProfile.from(Envelope.obj(NativeCore.nativeSaveCompanion(databasePath, json.toString())))
    }
    suspend fun memories(query: String = "", offset: Int = 0) = call {
        Envelope.array(NativeCore.nativeMemories(databasePath, query, 50, offset)).records(Memory::from)
    }
    suspend fun saveMemory(json: JSONObject) = call {
        Memory.from(Envelope.obj(NativeCore.nativeSaveMemory(databasePath, json.toString())))
    }
    suspend fun deleteMemory(memory: Memory) = call {
        Envelope.value(NativeCore.nativeDeleteMemory(databasePath, memory.id, memory.version)); Unit
    }
    suspend fun export() = call { Envelope.obj(NativeCore.nativeExport(databasePath)).toString(2) }
    suspend fun createConversation(title: String) = call {
        Conversation.from(Envelope.obj(NativeCore.nativeCreateConversation(databasePath, title)))
    }
    suspend fun messages(id: String, before: Long = 0) = call {
        Envelope.array(NativeCore.nativeMessages(databasePath, id, before, 50)).records(ChatMessage::from)
    }
    suspend fun tasks() = call { Envelope.array(NativeCore.nativeTasks(databasePath)).records(CompanionTask::from) }
    suspend fun proposeTask(text: String, zone: String) = call {
        TaskProposal.from(Envelope.obj(NativeCore.nativeProposeTask(databasePath, text, zone)))
    }
    suspend fun confirmTask(proposal: TaskProposal) = call {
        CompanionTask.from(Envelope.obj(NativeCore.nativeSaveTask(databasePath, proposal.json)))
    }
    suspend fun setTaskState(id: String, state: String) = call {
        CompanionTask.from(Envelope.obj(NativeCore.nativeSetTaskState(databasePath, id, state)))
    }
    suspend fun runDue(now: Long) = call {
        Envelope.array(NativeCore.nativeRunDue(databasePath, now)).records(Notice::from)
    }
    suspend fun acknowledgeNotice(id: String, outcome: String) = call {
        Envelope.value(NativeCore.nativeAcknowledgeNotification(databasePath, id, outcome)); Unit
    }
    suspend fun activity() = call { Envelope.array(NativeCore.nativeActivity(databasePath, 100)).records(ActivityEvent::from) }
    suspend fun saveSettings(settings: Settings) = call {
        Settings.from(Envelope.obj(NativeCore.nativeSaveSettings(databasePath, settings.json().toString())))
    }
    suspend fun discover(config: String) = call {
        Envelope.array(NativeCore.nativeDiscover(config)).records(ModelChoice::from)
    }
    suspend fun send(config: String, conversationId: String, prompt: String) = call {
        Envelope.obj(NativeCore.nativeSend(databasePath, config, conversationId, prompt)).getString("handle")
    }
    suspend fun poll(handle: String) = call {
        val j = Envelope.obj(NativeCore.nativePoll(handle))
        StreamBatch(j.getJSONArray("events").records { it }, j.getBoolean("done"))
    }
    suspend fun cancel(handle: String) = call { Envelope.value(NativeCore.nativeCancel(handle)); Unit }
}
