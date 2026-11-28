package io.wingman.app.core

import androidx.test.ext.junit.runners.AndroidJUnit4
import androidx.test.platform.app.InstrumentationRegistry
import androidx.work.WorkManager
import io.wingman.app.background.ReminderScheduling
import kotlinx.coroutines.runBlocking
import org.junit.Assert.assertEquals
import org.junit.Assert.assertTrue
import org.junit.Test
import org.junit.runner.RunWith
import java.time.Instant
import java.time.ZoneOffset
import java.util.concurrent.TimeUnit

/** Executes real scheduling/cancellation against WorkManager and the packaged native database. */
@RunWith(AndroidJUnit4::class)
class ReminderWorkManagerTest {
    @Test fun lastCompletedReminderLeavesNoRepeatingSweep() = runBlocking {
        val context = InstrumentationRegistry.getInstrumentation().targetContext
        val repository = CompanionRepository(context)
        val snapshot = repository.snapshot()
        if (snapshot.companion == null) repository.saveCompanion("Scheduling fixture","Calm","",null)
        // Real WorkManager workers may run immediately. Keep their real-time delivery checks
        // inside quiet hours while the explicit future run below falls outside that window.
        // This tests a held outbox without racing a legitimate background acknowledgement.
        val hour = Instant.now().atZone(ZoneOffset.UTC).hour
        val settings = Settings(proactiveEnabled = true, timezone = "UTC",
            quietStart = (hour + 23) % 24, quietEnd = (hour + 2) % 24)
        repository.saveSettings(settings)
        val proposal = repository.proposeTask("Remind me in 3 hours to check the fixture","UTC")
        repository.confirmTask(proposal)
        ReminderScheduling.reconcile(context,repository)
        val manager = WorkManager.getInstance(context)
        assertTrue(manager.getWorkInfosForUniqueWork("wingman-reminder-sweep")
            .get(30,TimeUnit.SECONDS).any { !it.state.isFinished })
        val task = repository.tasks().single { it.nextRunAt == proposal.nextRunAt }
        repository.setTaskState(task.id, "pause")
        ReminderScheduling.reconcile(context, repository)
        assertTrue(manager.getWorkInfosForUniqueWork("wingman-reminder-sweep")
            .get(30, TimeUnit.SECONDS).all { it.state.isFinished })
        assertTrue(manager.getWorkInfosForUniqueWork(ReminderScheduling.ONE_TIME_TAG)
            .get(30, TimeUnit.SECONDS).all { it.state.isFinished })
        repository.setTaskState(task.id, "resume")
        ReminderScheduling.reconcile(context, repository)
        assertTrue(manager.getWorkInfosForUniqueWork("wingman-reminder-sweep")
            .get(30, TimeUnit.SECONDS).any { !it.state.isFinished })
        val pending = repository.runDue(proposal.nextRunAt + 1).filter { it.eligible }
        assertEquals("The future occurrence must produce exactly one eligible notice", 1, pending.size)
        assertEquals(proposal.title, pending.single().body)
        assertTrue("Quiet hours must hold real-time delivery", repository.runDue(Instant.now().epochSecond).isEmpty())
        assertEquals("The held occurrence must remain durable", 1, repository.snapshot().pendingNotificationCount)
        repository.saveSettings(settings.copy(dailyLimit = 0))
        ReminderScheduling.reconcile(context, repository)
        assertTrue(manager.getWorkInfosForUniqueWork("wingman-reminder-sweep")
            .get(30, TimeUnit.SECONDS).all { it.state.isFinished })
        assertTrue(manager.getWorkInfosForUniqueWork(ReminderScheduling.ONE_TIME_TAG)
            .get(30, TimeUnit.SECONDS).all { it.state.isFinished })
        assertEquals("Zero limit must preserve the held outbox", 1, repository.snapshot().pendingNotificationCount)
        pending.forEach {
            repository.acknowledgeNotice(it.id,"permission_denied")
        }
        assertEquals(0, repository.snapshot().pendingNotificationCount)
        repository.saveSettings(settings)
        ReminderScheduling.reconcile(context,repository)
        assertTrue(manager.getWorkInfosForUniqueWork("wingman-reminder-sweep")
            .get(30,TimeUnit.SECONDS).all { it.state.isFinished })
        assertTrue(manager.getWorkInfosForUniqueWork(ReminderScheduling.ONE_TIME_TAG)
            .get(30,TimeUnit.SECONDS).all { it.state.isFinished })
    }
}
