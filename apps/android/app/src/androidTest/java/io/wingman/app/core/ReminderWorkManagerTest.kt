package io.wingman.app.core

import androidx.test.ext.junit.runners.AndroidJUnit4
import androidx.test.platform.app.InstrumentationRegistry
import androidx.work.WorkManager
import io.wingman.app.background.ReminderScheduling
import kotlinx.coroutines.runBlocking
import org.junit.Assert.assertTrue
import org.junit.Test
import org.junit.runner.RunWith
import java.util.concurrent.TimeUnit

/** Executes real scheduling/cancellation against WorkManager and the packaged native database. */
@RunWith(AndroidJUnit4::class)
class ReminderWorkManagerTest {
    @Test fun lastCompletedReminderLeavesNoRepeatingSweep() = runBlocking {
        val context = InstrumentationRegistry.getInstrumentation().targetContext
        val repository = CompanionRepository(context)
        val snapshot = repository.snapshot()
        if (snapshot.companion == null) repository.saveCompanion("Scheduling fixture","Calm","",null)
        repository.saveSettings(Settings(proactiveEnabled = true, timezone = "UTC", quietStart = 0, quietEnd = 0))
        val proposal = repository.proposeTask("Remind me in 1 day to check the fixture","UTC")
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
        repository.saveSettings(Settings(proactiveEnabled = true, timezone = "UTC", quietStart = 0,
            quietEnd = 0, dailyLimit = 0))
        assertTrue(repository.snapshot().pendingNotificationCount > 0)
        ReminderScheduling.reconcile(context, repository)
        assertTrue(manager.getWorkInfosForUniqueWork("wingman-reminder-sweep")
            .get(30, TimeUnit.SECONDS).all { it.state.isFinished })
        assertTrue(manager.getWorkInfosForUniqueWork(ReminderScheduling.ONE_TIME_TAG)
            .get(30, TimeUnit.SECONDS).all { it.state.isFinished })
        repository.saveSettings(Settings(proactiveEnabled = true, timezone = "UTC", quietStart = 0, quietEnd = 0))
        pending.forEach {
            repository.acknowledgeNotice(it.id,"permission_denied")
        }
        ReminderScheduling.reconcile(context,repository)
        assertTrue(manager.getWorkInfosForUniqueWork("wingman-reminder-sweep")
            .get(30,TimeUnit.SECONDS).all { it.state.isFinished })
        assertTrue(manager.getWorkInfosForUniqueWork(ReminderScheduling.ONE_TIME_TAG)
            .get(30,TimeUnit.SECONDS).all { it.state.isFinished })
    }
}
