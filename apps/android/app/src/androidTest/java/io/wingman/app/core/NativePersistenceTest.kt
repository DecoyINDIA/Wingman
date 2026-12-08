package io.wingman.app.core

import androidx.test.ext.junit.runners.AndroidJUnit4
import androidx.test.platform.app.InstrumentationRegistry
import io.wingman.app.security.CredentialVault
import io.wingman.app.security.ProviderConnection
import org.json.JSONObject
import org.junit.Assert.*
import org.junit.Test
import org.junit.runner.RunWith
import java.io.File
import java.security.MessageDigest
import java.util.UUID

/** Uses the packaged Rust .so and Android Keystore. No provider success is simulated. */
@RunWith(AndroidJUnit4::class)
class NativePersistenceTest {
    private val context = InstrumentationRegistry.getInstrumentation().targetContext
    private fun path() = context.noBackupFilesDir.resolve("test-" + UUID.randomUUID() + ".sqlite3").absolutePath

    @Test fun identityAndMemoryPersistThroughSeparateNativeCalls() {
        val path = path()
        val companion = Envelope.obj(NativeCore.nativeSaveCompanion(path,
            """{"name":"Finch","personality":"Calm","instructions":"Be clear."}"""))
        assertEquals("Finch", companion.getString("name"))
        val memory = Envelope.obj(NativeCore.nativeSaveMemory(path, JSONObject()
            .put("kind","semantic").put("content","I prefer quiet mornings").put("source","user")
            .put("confidence",1.0).put("confirmed",true).put("sensitive",false)
            .put("pinned",true).put("archived",false).toString()))
        val id = memory.getString("id")
        val version = memory.getLong("version")
        val snapshot = Envelope.obj(NativeCore.nativeSnapshot(path))
        assertEquals(companion.getString("id"), snapshot.getJSONObject("companion").getString("id"))
        assertEquals(1, snapshot.getInt("memory_count"))
        assertEquals(id, Envelope.array(NativeCore.nativeMemories(path,"quiet",20,0)).getJSONObject(0).getString("id"))
        val corrected = JSONObject(memory.toString()).put("expected_version",version).put("content","I prefer quiet evenings")
        Envelope.obj(NativeCore.nativeSaveMemory(path, corrected.toString()))
        assertThrows(WingmanException::class.java) { Envelope.value(NativeCore.nativeDeleteMemory(path,id,version)) }
        Envelope.value(NativeCore.nativeDeleteMemory(path,id,version + 1))
        assertEquals(0, Envelope.array(NativeCore.nativeMemories(path,"quiet",20,0)).length())
        assertEquals(0, Envelope.obj(NativeCore.nativeSnapshot(path)).getInt("memory_count"))
    }

    @Test fun scheduledOccurrenceReplaysPendingNotificationUntilAcknowledged() {
        val path = path()
        Envelope.value(NativeCore.nativeSaveCompanion(path, """{"name":"Finch","personality":"Calm","instructions":""}"""))
        val settings = Settings(proactiveEnabled = true, timezone = "UTC", quietStart = 0, quietEnd = 0, dailyLimit = 5)
        Envelope.value(NativeCore.nativeSaveSettings(path, settings.json().toString()))
        val proposal = Envelope.obj(NativeCore.nativeProposeTask(path,"Remind me in 1 minute to stretch","UTC"))
        Envelope.value(NativeCore.nativeSaveTask(path,proposal.toString()))
        val now = proposal.getLong("next_run_at") + 1
        val first = Envelope.array(NativeCore.nativeRunDue(path,now))
        assertEquals(1,first.length())
        val id = first.getJSONObject(0).getString("id")
        assertEquals(id,Envelope.array(NativeCore.nativeRunDue(path,now)).getJSONObject(0).getString("id"))
        Envelope.value(NativeCore.nativeAcknowledgeNotification(path,id,"posted"))
        assertEquals(0,Envelope.array(NativeCore.nativeRunDue(path,now)).length())
        assertEquals(1,Envelope.array(NativeCore.nativeTasks(path)).length())
    }

    @Test fun unsupportedActionsAndMalformedRecordsFailClosed() {
        val path = path()
        assertThrows(WingmanException::class.java) { Envelope.value(NativeCore.nativeSaveMemory(path,"{malformed")) }
        assertThrows(WingmanException::class.java) {
            Envelope.value(NativeCore.nativeProposeTask(path,"Research customers and email them every day","UTC"))
        }
        val settings = Settings().json().put("quiet_start_hour",27)
        assertThrows(WingmanException::class.java) { Envelope.value(NativeCore.nativeSaveSettings(path,settings.toString())) }
        val invalidBriefTime = Settings().json().put("brief_time_minutes", 1440)
        assertThrows(WingmanException::class.java) { Envelope.value(NativeCore.nativeSaveSettings(path, invalidBriefTime.toString())) }
    }

    @Test fun dailyBriefSyncRunsAndPersistsAcrossCalls() {
        val path = path()
        val base = java.time.Instant.now().epochSecond
        val offsetSeconds = if (Math.floorMod(base, 86_400L) < 22 * 3_600L) 0L else -5 * 3_600L
        val zone = if (offsetSeconds == 0L) "UTC" else "Etc/GMT+5"
        val briefTimeMinutes = (Math.floorMod(base + 60 + offsetSeconds, 86_400L) / 60L).toInt()
        val briefAt = base + 180

        assertNull(Envelope.objOrNull(NativeCore.nativeLatestBrief(path)))
        assertNull(Envelope.objOrNull(NativeCore.nativeSyncBriefTask(path, base)))

        val settings = Settings(
            proactiveEnabled = true,
            timezone = zone,
            quietStart = 0,
            quietEnd = 0,
            dailyLimit = 3,
            briefEnabled = true,
            briefTimeMinutes = briefTimeMinutes,
            language = "hinglish"
        )
        val savedSettings = Settings.from(Envelope.obj(NativeCore.nativeSaveSettings(path, settings.json().toString())))
        assertTrue(savedSettings.briefEnabled)
        assertEquals(briefTimeMinutes, savedSettings.briefTimeMinutes)
        assertEquals("hinglish", savedSettings.language)

        val briefTask = CompanionTask.from(Envelope.obj(NativeCore.nativeSyncBriefTask(path, base)))
        assertEquals("brief", briefTask.action)
        assertEquals("scheduled", briefTask.state)

        val proposal = Envelope.obj(NativeCore.nativeProposeTask(path, "Remind me in 30 minutes to check milk", zone))
        Envelope.value(NativeCore.nativeSaveTask(path, proposal.toString()))

        val notices = Envelope.array(NativeCore.nativeRunDue(path, briefAt)).records(Notice::from)
        assertEquals(1, notices.size)
        assertEquals(briefTask.id, notices[0].taskId)

        val latest = DailyBrief.from(Envelope.obj(NativeCore.nativeLatestBrief(path)))
        assertEquals(notices[0].id, latest.runId)
        assertEquals("Aaj ka daily brief", latest.title)
        assertTrue(latest.body.contains("check milk"))

        Envelope.value(NativeCore.nativeAcknowledgeNotification(path, latest.runId, "posted"))

        val disabled = settings.copy(briefEnabled = false)
        Envelope.value(NativeCore.nativeSaveSettings(path, disabled.json().toString()))
        assertNull(Envelope.objOrNull(NativeCore.nativeSyncBriefTask(path, briefAt + 60)))
    }

    @Test fun messagesWithSameTimestampPageByStableSequence() {
        val path = path()
        val assets = InstrumentationRegistry.getInstrumentation().context.assets
        val fixture = assets.open("paging-v1.json").bufferedReader().use { JSONObject(it.readText()) }
        // Copy a fully closed v1 store before the first JNI call. Android's SQLite
        // must never write a database owned by an open, bundled Rust SQLite handle.
        assets.open("paging-v1.sqlite3").use { input ->
            File(path).outputStream().use { output -> input.copyTo(output) }
        }
        val hash = MessageDigest.getInstance("SHA-256").digest(File(path).readBytes())
            .joinToString("") { "%02x".format(it) }
        assertEquals(fixture.getString("database_sha256"),hash)
        assertEquals(75,fixture.getInt("message_count"))
        assertEquals(0,fixture.getInt("stored_message_sequence"))
        val conversationId = fixture.getString("conversation_id")
        val latest = Envelope.array(NativeCore.nativeMessages(path,conversationId,0,50)).records(ChatMessage::from)
        val earlier = Envelope.array(NativeCore.nativeMessages(path,conversationId,latest.first().sequence,50)).records(ChatMessage::from)
        assertEquals(50,latest.size)
        assertEquals(25,earlier.size)
        val combined = earlier + latest
        assertEquals(75,combined.map { it.id }.toSet().size)
        assertEquals((0 until 75).map { "fixture-message-" + it },combined.map { it.id })
        assertTrue(combined.all { it.createdAt == fixture.getLong("created_at") })
        assertTrue(combined.zipWithNext().all { (previous,next) -> previous.sequence < next.sequence })
        assertTrue(earlier.last().sequence < latest.first().sequence)
        assertEquals(0,Envelope.array(NativeCore.nativeMessages(path,conversationId,earlier.first().sequence,50)).length())
    }

    @Test fun keystoreCredentialRoundTripDoesNotStorePlaintext() {
        val namespace = "wingman_test_" + UUID.randomUUID().toString().replace("-","")
        val vault = CredentialVault(context, namespace)
        val secret = "test-credential-" + UUID.randomUUID()
        try {
            vault.save(ProviderConnection("open_router","https://openrouter.ai/api/v1","fixture-model",secret))
            assertEquals(secret, JSONObject(vault.load()!!.requestJson()).getString("api_key"))
            assertFalse(context.getSharedPreferences(namespace + "_credentials_v1",0)
                .getString("connection","")!!.contains(secret))
            vault.disconnect()
            assertNull(vault.load())
        } finally { vault.disconnect() }
    }
}
