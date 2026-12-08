package io.wingman.app.core

import android.app.AlarmManager
import android.content.Intent
import androidx.compose.ui.test.SemanticsMatcher
import androidx.compose.ui.test.assertIsDisplayed
import androidx.compose.ui.test.hasClickAction
import androidx.compose.ui.test.hasScrollToNodeAction
import androidx.compose.ui.test.hasText
import androidx.compose.ui.test.junit4.createComposeRule
import androidx.compose.ui.test.onNodeWithText
import androidx.compose.ui.test.performClick
import androidx.compose.ui.test.performScrollToNode
import androidx.compose.ui.test.performTouchInput
import androidx.compose.ui.test.swipeUp
import androidx.test.ext.junit.runners.AndroidJUnit4
import androidx.test.platform.app.InstrumentationRegistry
import androidx.work.WorkManager
import io.wingman.app.background.BootRescheduleReceiver
import io.wingman.app.background.DeviceReminderHealth
import io.wingman.app.background.ExactAlarmScheduler
import io.wingman.app.background.ReminderDeliveryRunner
import io.wingman.app.background.ReminderScheduling
import io.wingman.app.ui.ReminderHealthScreen
import io.wingman.app.ui.WingmanTheme
import java.time.Instant
import java.time.ZoneOffset
import java.util.UUID
import java.util.concurrent.TimeUnit
import kotlinx.coroutines.runBlocking
import org.json.JSONObject
import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertTrue
import org.junit.Rule
import org.junit.Test
import org.junit.runner.RunWith

/**
 * Emulator delivery/boot/permission/doze suite for I8 (M7 item 3, D29).
 * Exercises real NativeCore JNI storage, exact-alarm/WorkManager reconciliation,
 * BootRescheduleReceiver action handling, blocked outcome & lateness tracking,
 * and the Reminder health Compose screen.
 */
@RunWith(AndroidJUnit4::class)
class ReminderDeliverySuiteTest {
    @get:Rule
    val compose = createComposeRule()

    private val context get() = InstrumentationRegistry.getInstrumentation().targetContext

    private fun tempDbPath(): String =
        context.noBackupFilesDir.resolve("delivery-${UUID.randomUUID()}.sqlite3").absolutePath

    @Test
    fun exactAlarmFallbackAndWorkManagerReconcileWithoutDuplicates() = runBlocking {
        val repo = CompanionRepository(context)
        if (repo.snapshot().companion == null) {
            repo.saveCompanion("Delivery fixture", "Calm", "", null)
        }
        val hour = Instant.now().atZone(ZoneOffset.UTC).hour
        val quietSettings = Settings(
            proactiveEnabled = true,
            timezone = "UTC",
            quietStart = (hour + 23) % 24,
            quietEnd = (hour + 2) % 24,
            dailyLimit = 5
        )
        repo.saveSettings(quietSettings)

        val proposal = repo.proposeTask("Remind me in 4 hours to test exact alarm", "UTC")
        val saved = repo.confirmTask(proposal)
        ReminderScheduling.reconcile(context, repo)

        val manager = WorkManager.getInstance(context)
        assertTrue(
            manager.getWorkInfosForUniqueWork(ReminderScheduling.ONE_TIME_TAG)
                .get(30, TimeUnit.SECONDS)
                .any { !it.state.isFinished }
        )

        // Exact alarm scheduler returns true when permitted, or cleanly cancels when denied.
        val armed = ExactAlarmScheduler.schedule(context, proposal.nextRunAt)
        assertEquals(ExactAlarmScheduler.canScheduleExactAlarms(context), armed)

        // Cancelling the task tears down both exact alarm and periodic/one-time WorkManager jobs.
        repo.setTaskState(saved.id, "cancel")
        ReminderScheduling.reconcile(context, repo)
        assertTrue(
            manager.getWorkInfosForUniqueWork(ReminderScheduling.ONE_TIME_TAG)
                .get(30, TimeUnit.SECONDS)
                .all { it.state.isFinished }
        )
    }

    @Test
    fun bootAndTimeChangeActionsAreHandledAndDeliverDueWithoutDuplicates() = runBlocking {
        assertTrue(BootRescheduleReceiver.isSupportedAction(Intent.ACTION_BOOT_COMPLETED))
        assertTrue(BootRescheduleReceiver.isSupportedAction(Intent.ACTION_TIME_CHANGED))
        assertTrue(BootRescheduleReceiver.isSupportedAction(Intent.ACTION_TIMEZONE_CHANGED))
        assertTrue(
            BootRescheduleReceiver.isSupportedAction(
                AlarmManager.ACTION_SCHEDULE_EXACT_ALARM_PERMISSION_STATE_CHANGED
            )
        )

        val path = tempDbPath()
        Envelope.value(
            NativeCore.nativeSaveCompanion(
                path,
                """{"name":"Finch","personality":"Calm","instructions":""}"""
            )
        )
        val settings = Settings(
            proactiveEnabled = true,
            timezone = "UTC",
            quietStart = 0,
            quietEnd = 0,
            dailyLimit = 5
        )
        Envelope.value(NativeCore.nativeSaveSettings(path, settings.json().toString()))

        val secretReminder = "CANARY_INSTRUMENTED_REMINDER_SECRET"
        val proposal = Envelope.obj(
            NativeCore.nativeProposeTask(path, "Remind me in 1 minute to $secretReminder", "UTC")
        )
        Envelope.value(NativeCore.nativeSaveTask(path, proposal.toString()))
        val dueAt = proposal.getLong("next_run_at")

        // First delivery simulates 95s delay (e.g. post-boot or doze exit).
        val firstRun = Envelope.array(NativeCore.nativeRunDue(path, dueAt + 95)).records(Notice::from)
        assertEquals(1, firstRun.size)
        val noticeId = firstRun[0].id

        Envelope.value(
            NativeCore.nativeRecordNotificationOutcome(path, noticeId, "posted", "", dueAt + 95)
        )
        // Re-running due at the same or later timestamp never duplicates the already-acknowledged reminder.
        assertEquals(0, Envelope.array(NativeCore.nativeRunDue(path, dueAt + 120)).length())

        val health = ReminderHealthSummary.from(Envelope.obj(NativeCore.nativeReminderHealth(path)))
        assertEquals(1L, health.postedCount)
        assertEquals(1L, health.latenessSampleCount)
        assertEquals(1L, health.within2mCount)
        assertEquals(95L, health.lastLatenessSeconds)

        // Second reminder records a blocked outcome cleanly.
        val proposal2 = Envelope.obj(
            NativeCore.nativeProposeTask(path, "Remind me in 2 minutes to $secretReminder", "UTC")
        )
        Envelope.value(NativeCore.nativeSaveTask(path, proposal2.toString()))
        val dueAt2 = proposal2.getLong("next_run_at")
        val secondRun = Envelope.array(NativeCore.nativeRunDue(path, dueAt2 + 10)).records(Notice::from)
        assertEquals(1, secondRun.size)
        Envelope.value(
            NativeCore.nativeRecordNotificationOutcome(
                path,
                secondRun[0].id,
                "blocked",
                "notifications_disabled",
                dueAt2 + 15
            )
        )

        val rawDiag = NativeCore.nativeRedactedDiagnostics(path)
        val diag = RedactedDiagnosticsSummary.from(Envelope.obj(rawDiag))
        assertEquals(2, diag.schemaVersion)
        assertEquals(1L, diag.reminderHealth.postedCount)
        assertEquals(1L, diag.reminderHealth.blockedCount)
        assertEquals("notifications_disabled", diag.reminderHealth.lastBlockedReason)
        assertFalse(rawDiag.contains(secretReminder))
    }

    @Test
    fun reminderHealthScreenDisplaysStatusChecksAndTriggersReport() {
        var fixNotifTapped = 0
        var fixAlarmTapped = 0
        var fixBatteryTapped = 0
        var oemTapped = 0
        var reportTapped = 0

        val status = DeviceReminderHealth(
            notificationsEnabled = false,
            notificationBlockedReason = "notifications_disabled",
            exactAlarmsAllowed = false,
            ignoringBatteryOptimizations = false,
            oemGuidance = OemGuidance.guidanceFor(OemVendor.XIAOMI_REDMI_POCO)
        )
        val health = ReminderHealthSummary(
            activeReminderCount = 2,
            pendingNotificationCount = 0,
            postedCount = 3,
            blockedCount = 1,
            suppressedCount = 0,
            lastBlockedReason = "notifications_disabled",
            latenessSampleCount = 3,
            within2mCount = 2,
            within15mCount = 1,
            over15mCount = 0,
            lastLatenessSeconds = 45,
            maxLatenessSeconds = 300,
            avgLatenessSeconds = 120
        )

        compose.setContent {
            WingmanTheme {
                ReminderHealthScreen(
                    deviceStatus = status,
                    health = health,
                    reportPreviewProvider = { "Wingman Diagnostics Report (Redacted)" },
                    onBack = {},
                    onFixNotifications = { fixNotifTapped++ },
                    onFixExactAlarm = { fixAlarmTapped++ },
                    onFixBattery = { fixBatteryTapped++ },
                    onOpenOemAutostart = { oemTapped++ },
                    onReportProblem = { reportTapped++ }
                )
            }
        }

        // performScrollToNode scrolls at LazyColumn item granularity. The three device-status rows live in
        // one tall Panel item, so a row can be composed yet clipped below the fold on short or low-density
        // screens. Nudge the list until the target is actually on screen; the assertion stays strict.
        val scrollTo: (SemanticsMatcher) -> Unit = { matcher ->
            compose.onNode(hasScrollToNodeAction()).performScrollToNode(matcher)
            var attempts = 0
            while (attempts < 6 && runCatching { compose.onNode(matcher).assertIsDisplayed() }.isFailure) {
                compose.onNode(hasScrollToNodeAction()).performTouchInput {
                    swipeUp(startY = bottom * 0.8f, endY = bottom * 0.5f)
                }
                attempts++
            }
        }
        compose.onNodeWithText("Reminder health").assertIsDisplayed()
        scrollTo(hasText("Blocked"))
        compose.onNodeWithText("Blocked").assertIsDisplayed()
        scrollTo(hasText("May be late"))
        compose.onNodeWithText("May be late").assertIsDisplayed()
        scrollTo(hasText("Restricted"))
        compose.onNodeWithText("Restricted").assertIsDisplayed()
        val reportButton = hasText("Report a problem") and hasClickAction()
        scrollTo(reportButton)
        compose.onNode(reportButton).performClick()
        assertEquals(1, reportTapped)

        // Verify OemGuidance.launchFirstResolvable safely skips unresolvable or throwing intents and falls back.
        val attempted = mutableListOf<String>()
        val fallbackLaunched = OemGuidance.launchFirstResolvable(
            context = context,
            candidates = listOf(
                Intent("wingman.test.UNRESOLVABLE"),
                Intent("wingman.test.THROWS"),
                Intent("wingman.test.FALLBACK")
            ),
            canResolve = { it.action != "wingman.test.UNRESOLVABLE" },
            starter = { intent ->
                attempted += intent.action.orEmpty()
                if (intent.action == "wingman.test.THROWS") {
                    throw SecurityException("simulated OEM refusal")
                }
            }
        )
        assertTrue(fallbackLaunched)
        assertEquals(listOf("wingman.test.THROWS", "wingman.test.FALLBACK"), attempted)
    }

    @Test
    fun reminderDeliveryRunnerCanReconcileEmptyStoreCleanly() = runBlocking {
        // Sanity check that runner + DeviceReminderHealth.read do not throw on device/emulator.
        val deviceHealth = DeviceReminderHealth.read(context)
        assertTrue(deviceHealth.oemGuidance.steps.isNotEmpty())
        val repo = CompanionRepository(context)
        ReminderDeliveryRunner.deliverDueAndReconcile(
            context = context,
            repository = repo,
            nowEpochSec = Instant.now().epochSecond
        )
        val snapJson = Envelope.obj(NativeCore.nativeSnapshot(repo.databasePath))
        assertEquals(2, snapJson.getInt("schema_version"))
    }
}
