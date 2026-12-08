package io.wingman.app.core

import android.app.AlarmManager
import android.content.Intent
import io.wingman.app.WingmanController
import io.wingman.app.background.BootRescheduleReceiver
import io.wingman.app.background.ReminderSchedulePlan
import io.wingman.app.background.ScheduleMode
import kotlinx.coroutines.runBlocking
import org.junit.Assert.*
import org.junit.Test

class ReminderHealthAndDiagnosticsTest {

    @Test
    fun oemVendorDetectionCoversIndianTargetManufacturersAndFallback() {
        assertEquals(OemVendor.VIVO_IQOO, OemGuidance.detectVendor("vivo", "vivo"))
        assertEquals(OemVendor.VIVO_IQOO, OemGuidance.detectVendor("vivo", "iQOO"))
        assertEquals(OemVendor.OPPO_REALME_ONEPLUS, OemGuidance.detectVendor("OPPO", "OPPO"))
        assertEquals(OemVendor.OPPO_REALME_ONEPLUS, OemGuidance.detectVendor("realme", "realme"))
        assertEquals(OemVendor.OPPO_REALME_ONEPLUS, OemGuidance.detectVendor("OnePlus", "OnePlus"))
        assertEquals(OemVendor.XIAOMI_REDMI_POCO, OemGuidance.detectVendor("Xiaomi", "Redmi"))
        assertEquals(OemVendor.XIAOMI_REDMI_POCO, OemGuidance.detectVendor("Xiaomi", "POCO"))
        assertEquals(OemVendor.SAMSUNG, OemGuidance.detectVendor("samsung", "samsung"))
        assertEquals(OemVendor.GENERIC, OemGuidance.detectVendor("Google", "Pixel"))

        for (vendor in OemVendor.entries) {
            val info = OemGuidance.guidanceFor(vendor)
            assertTrue(info.steps.isNotEmpty())
            assertTrue(info.summary.isNotBlank())
        }
    }

    @Test
    fun schedulePlanSelectsExactAlarmOrHonestWorkManagerFallback() {
        val now = 1_800_000_000L
        val exact = ReminderSchedulePlan.compute(
            nowEpochSec = now,
            nextRunAtEpochSec = now + 300,
            pendingCount = 0,
            exactAlarmsAllowed = true
        )
        assertEquals(ScheduleMode.EXACT_ALARM, exact.mode)
        assertEquals(now + 300, exact.triggerAtEpochSec)
        assertEquals(300L, exact.delaySeconds)
        assertFalse(exact.mayBeLate)

        val fallback = ReminderSchedulePlan.compute(
            nowEpochSec = now,
            nextRunAtEpochSec = now + 300,
            pendingCount = 0,
            exactAlarmsAllowed = false
        )
        assertEquals(ScheduleMode.WORK_MANAGER_FALLBACK, fallback.mode)
        assertEquals(now + 300, fallback.triggerAtEpochSec)
        assertEquals(300L, fallback.delaySeconds)
        assertTrue(fallback.mayBeLate)

        val immediatePending = ReminderSchedulePlan.compute(
            nowEpochSec = now,
            nextRunAtEpochSec = now + 600,
            pendingCount = 1,
            exactAlarmsAllowed = false
        )
        assertEquals(ScheduleMode.WORK_MANAGER_FALLBACK, immediatePending.mode)
        assertEquals(now, immediatePending.triggerAtEpochSec)
        assertEquals(0L, immediatePending.delaySeconds)
        assertTrue(immediatePending.mayBeLate)

        val idle = ReminderSchedulePlan.compute(
            nowEpochSec = now,
            nextRunAtEpochSec = null,
            pendingCount = 0,
            exactAlarmsAllowed = true
        )
        assertEquals(ScheduleMode.IDLE, idle.mode)
        assertNull(idle.triggerAtEpochSec)
    }

    @Test
    fun redactedDiagnosticsCanaryNeverLeaksUserOrReminderText() {
        val secretCanary = "CANARY_ANDROID_SECRET_9911_CALL_MUMMY"
        val input = DiagnosticsReportInput(
            appVersionName = "0.1.0-dev.1",
            appVersionCode = 1,
            androidRelease = "15",
            sdkInt = 35,
            manufacturer = "Xiaomi",
            model = "Redmi Note 13",
            detectedVendor = OemVendor.XIAOMI_REDMI_POCO,
            notificationsEnabled = false,
            notificationBlockedReason = secretCanary,
            exactAlarmsAllowed = false,
            ignoringBatteryOptimizations = false,
            coreDiagnostics = RedactedDiagnosticsSummary(
                schemaVersion = 2,
                coreVersion = "0.1.0-dev.1",
                memoryCount = 14,
                conversationCount = 4,
                proactiveEnabled = true,
                quietHoursConfigured = true,
                dailyNotificationLimit = 3,
                briefEnabled = false,
                remoteAiEnabled = false,
                freeOnly = true,
                reminderHealth = ReminderHealthSummary(
                    activeReminderCount = 2,
                    pendingNotificationCount = 1,
                    postedCount = 6,
                    blockedCount = 2,
                    suppressedCount = 1,
                    lastBlockedReason = secretCanary,
                    latenessSampleCount = 6,
                    within2mCount = 5,
                    within15mCount = 1,
                    over15mCount = 0,
                    lastLatenessSeconds = 42,
                    maxLatenessSeconds = 300,
                    avgLatenessSeconds = 75
                )
            )
        )

        val report = DiagnosticsReport.buildRedactedReport(input)
        assertFalse("Secret canary leaked into redacted report:\n$report", report.contains(secretCanary))
        assertTrue(report.contains("0.1.0-dev.1"))
        assertTrue(report.contains("Xiaomi Redmi Note 13"))
        assertTrue(report.contains("Xiaomi / Redmi / POCO"))
        assertTrue(report.contains("Notifications enabled: no"))
        assertTrue(report.contains("Exact alarms allowed: no"))
        assertTrue(report.contains("Battery optimization unrestricted: no"))
        assertTrue(report.contains("samples=6, <=2m=5, 2-15m=1, >15m=0"))
    }

    @Test
    fun bootRescheduleReceiverMatchesExpectedSystemActionsOnly() {
        assertTrue(BootRescheduleReceiver.isSupportedAction(Intent.ACTION_BOOT_COMPLETED))
        assertTrue(BootRescheduleReceiver.isSupportedAction(Intent.ACTION_MY_PACKAGE_REPLACED))
        assertTrue(BootRescheduleReceiver.isSupportedAction(Intent.ACTION_TIME_CHANGED))
        assertTrue(BootRescheduleReceiver.isSupportedAction(Intent.ACTION_TIMEZONE_CHANGED))
        assertTrue(
            BootRescheduleReceiver.isSupportedAction(
                AlarmManager.ACTION_SCHEDULE_EXACT_ALARM_PERMISSION_STATE_CHANGED
            )
        )
        assertFalse(BootRescheduleReceiver.isSupportedAction(Intent.ACTION_VIEW))
        assertFalse(BootRescheduleReceiver.isSupportedAction(null))
    }

    @Test
    fun oemGuidanceIncludesSafeCandidateActivitiesForIndianVendors() {
        assertTrue(OemGuidance.guidanceFor(OemVendor.VIVO_IQOO).candidateActivities.size >= 2)
        assertTrue(OemGuidance.guidanceFor(OemVendor.OPPO_REALME_ONEPLUS).candidateActivities.size >= 2)
        assertTrue(OemGuidance.guidanceFor(OemVendor.XIAOMI_REDMI_POCO).candidateActivities.size >= 2)
        assertTrue(OemGuidance.guidanceFor(OemVendor.SAMSUNG).candidateActivities.size >= 2)
        assertTrue(OemGuidance.guidanceFor(OemVendor.GENERIC).candidateActivities.isEmpty())
    }

    @Test
    fun checkDueRecordsBlockedOutcomeWhenOsBlocksNotifications() = runBlocking {
        val acked = mutableListOf<Pair<String, String>>()
        val gateway = object : CompanionGateway {
            override suspend fun snapshot() = Snapshot(
                companion = CompanionProfile("c1", "Finch", "Calm", "", 1),
                conversations = emptyList(),
                memoryCount = 0,
                activeTaskCount = 1,
                pendingNotificationCount = 1,
                settings = Settings(timezone = "Asia/Kolkata", proactiveEnabled = true)
            )
            override suspend fun saveCompanion(name: String, personality: String, instructions: String, version: Long?) =
                CompanionProfile("c1", name, personality, instructions, 1)
            override suspend fun memories(query: String, offset: Int) = emptyList<Memory>()
            override suspend fun saveMemory(json: org.json.JSONObject) = throw UnsupportedOperationException()
            override suspend fun deleteMemory(memory: Memory) = Unit
            override suspend fun export() = "{}"
            override suspend fun createConversation(title: String) = Conversation("c", title, 1)
            override suspend fun messages(id: String, before: Long) = emptyList<ChatMessage>()
            override suspend fun tasks() = emptyList<CompanionTask>()
            override suspend fun proposeTask(text: String, zone: String) = throw UnsupportedOperationException()
            override suspend fun confirmTask(proposal: TaskProposal) = throw UnsupportedOperationException()
            override suspend fun setTaskState(id: String, state: String) = throw UnsupportedOperationException()
            override suspend fun runDue(now: Long) = listOf(
                Notice("run-blocked-1", "Reminder", "Pay EMI", true, "eligible", "task-1")
            )
            override suspend fun acknowledgeNotice(id: String, outcome: String) {
                acked += id to outcome
            }
            override suspend fun syncBriefTask(now: Long) = null
            override suspend fun latestBrief() = null
            override suspend fun activity() = emptyList<ActivityEvent>()
            override suspend fun saveSettings(settings: Settings) = settings
            override suspend fun discover(config: String) = emptyList<ModelChoice>()
            override suspend fun send(config: String, conversationId: String, prompt: String, routeState: String) = SendStart("", "rung0")
            override suspend fun poll(handle: String) = StreamBatch(emptyList(), true)
            override suspend fun cancel(handle: String) = Unit
        }
        val ctrl = WingmanController(
            gateway = gateway,
            briefStore = object : io.wingman.app.core.BriefDismissalStore {
                override fun acknowledgedIds() = emptySet<String>()
                override fun markAcknowledged(runId: String) = Unit
            },
            credentials = object : io.wingman.app.CredentialGateway {
                override suspend fun load() = null
                override suspend fun save(connection: io.wingman.app.security.ProviderConnection) = Unit
                override suspend fun disconnect() = Unit
            },
            savedState = object : io.wingman.app.SavedStateGateway {
                override fun getConversationId(): String? = null
                override fun setConversationId(id: String?) = Unit
                override fun getComposer() = ""
                override fun setComposer(text: String) = Unit
            },
            scope = this,
            showNotification = { _, _ -> "blocked" },
            autoRefresh = false
        )

        ctrl.checkDueNow()
        assertEquals(listOf("run-blocked-1" to "blocked"), acked)
    }
}
