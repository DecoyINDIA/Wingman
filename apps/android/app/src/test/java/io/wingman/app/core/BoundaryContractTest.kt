package io.wingman.app.core

import org.junit.Assert.*
import org.junit.Test
import org.json.JSONObject

class BoundaryContractTest {
    @Test fun deniedEnvelopeCannotBecomeSuccessfulEmptyData() {
        val error = assertThrows(WingmanException::class.java) {
            Envelope.value("""{"ok":false,"error":{"code":"paid_usage_denied","message":"Paid usage is blocked.","retryable":false}}""")
        }
        assertEquals("paid_usage_denied", error.code)
        assertFalse(error.retryable)
    }
    @Test fun missingSuccessDataIsRejected() {
        assertThrows(WingmanException::class.java) { Envelope.value("""{"ok":true}""") }
        assertNull(Envelope.value("""{"ok":true,"data":null}"""))
    }
    @Test fun correctedMemoryPreservesRetentionAndVersionForConflictChecking() {
        val memory = Memory.from(JSONObject("""{
            "id":"m1","kind":"semantic","content":"A confirmed preference","source":"user",
            "sensitive":true,"pinned":true,"confirmed":true,"confidence":1.0,
            "version":7,"updated_at":100,"expires_at":200,"archived":false
        }"""))
        val request = memory.copy(content = "A corrected preference").saveJson()
        assertEquals(7, request.getLong("expected_version"))
        assertEquals(200, request.getLong("expires_at"))
        assertTrue(request.getBoolean("sensitive"))
        assertTrue(request.getBoolean("confirmed"))
    }
    @Test fun forwardIncompatibleSnapshotIsNotSilentlyInterpreted() {
        assertThrows(WingmanException::class.java) { Snapshot.from(JSONObject("""{"schema_version":3}""")) }
        assertThrows(WingmanException::class.java) { Snapshot.from(JSONObject("""{"schema_version":1}""")) }
    }
    @Test fun legacySettingsJsonDefaultsBriefFieldsAndLanguage() {
        val parsed = Settings.from(JSONObject("""{
            "memory_enabled": true,
            "proactive_enabled": false,
            "timezone": "Asia/Kolkata",
            "quiet_start_hour": 22,
            "quiet_end_hour": 8,
            "daily_notification_limit": 3,
            "paused_until": null,
            "share_sensitive": false,
            "remote_ai_enabled": false,
            "free_only": true,
            "autonomy": "manual"
        }"""))
        assertFalse(parsed.briefEnabled)
        assertEquals(480, parsed.briefTimeMinutes)
        assertEquals("en", parsed.language)
    }
    @Test fun settingsBriefFieldsAndLanguageRoundTripJson() {
        val original = Settings(
            timezone = "Asia/Kolkata",
            briefEnabled = true,
            briefTimeMinutes = 7 * 60 + 30,
            language = "hi-IN"
        )
        val json = original.json()
        assertTrue(json.getBoolean("brief_enabled"))
        assertEquals(450, json.getInt("brief_time_minutes"))
        assertEquals("hi", json.getString("language"))

        val parsed = Settings.from(json)
        assertTrue(parsed.briefEnabled)
        assertEquals(450, parsed.briefTimeMinutes)
        assertEquals("hi", parsed.language)
    }
    @Test fun dailyBriefParsingHandlesNullAndValidPayloads() {
        assertNull(Envelope.objOrNull("""{"ok":true,"data":null}"""))
        assertThrows(WingmanException::class.java) {
            Envelope.objOrNull("""{"ok":true,"data":"not-an-object"}""")
        }
        val obj = Envelope.objOrNull("""{
            "ok": true,
            "data": {
                "run_id": "run-123",
                "task_id": "task-456",
                "completed_at": 1796697000,
                "title": "Aaj ka daily brief",
                "body": "Aaj ke reminders:\n- Call Mummy (09:00)"
            }
        }""")!!
        val brief = DailyBrief.from(obj)
        assertEquals("run-123", brief.runId)
        assertEquals("task-456", brief.taskId)
        assertEquals(1796697000L, brief.completedAt)
        assertEquals("Aaj ka daily brief", brief.title)
        assertTrue(brief.body.contains("Call Mummy"))
    }
    @Test fun briefTimeFormattingAndLanguageNormalization() {
        assertEquals("00:00", formatBriefMinutes(0))
        assertEquals("08:00", formatBriefMinutes(480))
        assertEquals("23:59", formatBriefMinutes(1439))
        assertEquals("00:00", formatBriefMinutes(-5))
        assertEquals("23:59", formatBriefMinutes(1440))

        assertEquals("en", normalizeBriefLanguage("en"))
        assertEquals("en", normalizeBriefLanguage("EN-IN"))
        assertEquals("hi", normalizeBriefLanguage("hi"))
        assertEquals("hi", normalizeBriefLanguage("हिन्दी"))
        assertEquals("hinglish", normalizeBriefLanguage("hinglish"))
        assertEquals("hinglish", normalizeBriefLanguage("hi-Latn"))
        assertEquals("en", normalizeBriefLanguage("unknown"))
    }
    @Test fun reminderHealthAndDiagnosticsParseCleanly() {
        val healthJson = JSONObject("""{
            "active_reminder_count": 2,
            "pending_notification_count": 1,
            "posted_count": 5,
            "blocked_count": 1,
            "suppressed_count": 3,
            "last_blocked_reason": "channel_blocked",
            "lateness_sample_count": 5,
            "within_2m_count": 4,
            "within_15m_count": 1,
            "over_15m_count": 0,
            "last_lateness_seconds": 18,
            "max_lateness_seconds": 210,
            "avg_lateness_seconds": 60
        }""")
        val health = ReminderHealthSummary.from(healthJson)
        assertEquals(2L, health.activeReminderCount)
        assertEquals(5L, health.postedCount)
        assertEquals(1L, health.blockedCount)
        assertEquals("channel_blocked", health.lastBlockedReason)
        assertEquals(18L, health.lastLatenessSeconds)

        val diagJson = JSONObject("""{
            "schema_version": 2,
            "core_version": "0.1.0-dev.1",
            "memory_count": 12,
            "conversation_count": 3,
            "proactive_enabled": true,
            "quiet_hours_configured": true,
            "daily_notification_limit": 5,
            "brief_enabled": true,
            "remote_ai_enabled": false,
            "free_only": true,
            "reminder_health": $healthJson
        }""")
        val diag = RedactedDiagnosticsSummary.from(diagJson)
        assertEquals(2, diag.schemaVersion)
        assertEquals(12L, diag.memoryCount)
        assertEquals(5, diag.dailyNotificationLimit)
        assertEquals(210L, diag.reminderHealth.maxLatenessSeconds)
    }
}
