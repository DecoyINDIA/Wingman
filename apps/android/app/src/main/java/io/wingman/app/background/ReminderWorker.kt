package io.wingman.app.background

import android.Manifest
import android.app.NotificationChannel
import android.app.NotificationManager
import android.app.PendingIntent
import android.content.Context
import android.content.Intent
import android.content.pm.PackageManager
import android.os.Build
import androidx.core.app.NotificationCompat
import androidx.core.app.NotificationManagerCompat
import androidx.core.content.ContextCompat
import androidx.work.CoroutineWorker
import androidx.work.ExistingPeriodicWorkPolicy
import androidx.work.ExistingWorkPolicy
import androidx.work.OneTimeWorkRequestBuilder
import androidx.work.PeriodicWorkRequestBuilder
import androidx.work.WorkManager
import androidx.work.WorkerParameters
import androidx.work.await
import io.wingman.app.MainActivity
import io.wingman.app.R
import io.wingman.app.core.CompanionRepository
import io.wingman.app.core.Notice
import java.time.Instant
import java.util.concurrent.TimeUnit
import kotlinx.coroutines.CancellationException
import kotlinx.coroutines.sync.Mutex
import kotlinx.coroutines.sync.withLock

data class NotificationDeliveryResult(
    val outcome: String,
    val blockedReason: String? = null
)

class ReminderWorker(context: Context, params: WorkerParameters) : CoroutineWorker(context, params) {
    override suspend fun doWork(): Result {
        return try {
            val repository = CompanionRepository(applicationContext)
            val now = Instant.now().epochSecond
            ReminderDeliveryRunner.deliverDueAndReconcile(
                context = applicationContext,
                repository = repository,
                nowEpochSec = now,
                fromWorker = true,
                executingOneTime = tags.contains(ReminderScheduling.ONE_TIME_TAG)
            )
            Result.success()
        } catch (cancelled: CancellationException) {
            throw cancelled
        } catch (_: Exception) {
            // The domain queue is durable; retry delivery checks with WorkManager's bounded policy.
            if (runAttemptCount < 3) Result.retry() else Result.failure()
        }
    }
}

object ReminderScheduling {
    const val ONE_TIME_TAG = "wingman-next-reminder"
    private const val SWEEP_WORK = "wingman-reminder-sweep"
    private val schedulingMutex = Mutex()

    suspend fun reconcile(
        context: Context,
        repository: CompanionRepository,
        fromWorker: Boolean = false,
        executingOneTime: Boolean = false
    ) = schedulingMutex.withLock {
        // Read inside the scheduling mutex. Passing an old UI snapshot could recreate an idle sweep
        // after the worker has completed the last task, or cancel a newly created task's wake-up.
        val snapshot = repository.snapshot()
        val active = repository.tasks().filter {
            it.state in setOf("scheduled", "pending", "retrying", "running")
        }
        // A zero daily limit requires an explicit settings change before delivery can resume.
        // Keep the durable queue, but do not wake an otherwise idle app just to reject it again.
        val pending = if (snapshot.settings.proactiveEnabled && snapshot.settings.dailyLimit > 0) {
            snapshot.pendingNotificationCount
        } else {
            0
        }
        val manager = WorkManager.getInstance(context)
        if (!needsWork(active.size, pending)) {
            ExactAlarmScheduler.cancel(context)
            // Let the currently executing one-time worker finish naturally after the durable ack.
            if (!executingOneTime) manager.cancelUniqueWork(ONE_TIME_TAG).await()
            // Cancel the periodic worker last, because it may be the caller of this method.
            manager.cancelUniqueWork(SWEEP_WORK).await()
            return@withLock
        }

        manager.enqueueUniquePeriodicWork(
            SWEEP_WORK,
            ExistingPeriodicWorkPolicy.KEEP,
            PeriodicWorkRequestBuilder<ReminderWorker>(15, TimeUnit.MINUTES).build()
        ).await()

        val nowEpoch = Instant.now().epochSecond
        val next = if (pending > 0) nowEpoch else active.mapNotNull { it.nextRunAt }.minOrNull()
        val plan = ReminderSchedulePlan.compute(
            nowEpochSec = nowEpoch,
            nextRunAtEpochSec = next,
            pendingCount = pending,
            exactAlarmsAllowed = ExactAlarmScheduler.canScheduleExactAlarms(context)
        )
        if (plan.mode == ScheduleMode.EXACT_ALARM && plan.triggerAtEpochSec != null) {
            ExactAlarmScheduler.schedule(context, plan.triggerAtEpochSec)
        } else {
            ExactAlarmScheduler.cancel(context)
        }

        if (fromWorker || plan.triggerAtEpochSec == null) return@withLock
        manager.enqueueUniqueWork(
            ONE_TIME_TAG,
            ExistingWorkPolicy.REPLACE,
            OneTimeWorkRequestBuilder<ReminderWorker>()
                .addTag(ONE_TIME_TAG)
                .setInitialDelay(plan.delaySeconds, TimeUnit.SECONDS)
                .build()
        ).await()
    }

    internal fun needsWork(runnableTaskCount: Int, pendingNotificationCount: Int) =
        runnableTaskCount > 0 || pendingNotificationCount > 0
}

object ReminderNotifications {
    private const val CHANNEL = "wingman_reminders"

    fun blockedReason(context: Context): String? {
        if (Build.VERSION.SDK_INT >= 33 &&
            ContextCompat.checkSelfPermission(context, Manifest.permission.POST_NOTIFICATIONS) !=
            PackageManager.PERMISSION_GRANTED
        ) {
            return "post_notifications_denied"
        }
        if (!NotificationManagerCompat.from(context).areNotificationsEnabled()) {
            return "notifications_disabled"
        }
        val manager = context.getSystemService(NotificationManager::class.java)
        if (manager?.getNotificationChannel(CHANNEL)?.importance == NotificationManager.IMPORTANCE_NONE) {
            return "channel_blocked"
        }
        return null
    }

    fun permitted(context: Context): Boolean = blockedReason(context) == null

    fun show(context: Context, notice: Notice, openScreen: String = "Tasks"): String =
        showWithDetail(context, notice, openScreen).outcome

    fun showWithDetail(
        context: Context,
        notice: Notice,
        openScreen: String = "Tasks"
    ): NotificationDeliveryResult {
        blockedReason(context)?.let { reason ->
            return NotificationDeliveryResult(outcome = "blocked", blockedReason = reason)
        }
        val manager = context.getSystemService(NotificationManager::class.java)
            ?: return NotificationDeliveryResult(outcome = "blocked", blockedReason = "notifications_disabled")
        manager.createNotificationChannel(
            NotificationChannel(
                CHANNEL,
                context.getString(R.string.reminders_channel_name),
                NotificationManager.IMPORTANCE_DEFAULT
            ).apply {
                description = context.getString(R.string.reminders_channel_description)
            }
        )
        if (manager.getNotificationChannel(CHANNEL)?.importance == NotificationManager.IMPORTANCE_NONE) {
            return NotificationDeliveryResult(outcome = "blocked", blockedReason = "channel_blocked")
        }
        val intent = Intent(context, MainActivity::class.java).putExtra("open_screen", openScreen)
        val requestCode = if (openScreen == "Companion") 1 else 0
        val pending = PendingIntent.getActivity(
            context,
            requestCode,
            intent,
            PendingIntent.FLAG_UPDATE_CURRENT or PendingIntent.FLAG_IMMUTABLE
        )
        val notification = NotificationCompat.Builder(context, CHANNEL)
            .setSmallIcon(R.drawable.ic_notification)
            .setContentTitle(notice.title)
            .setContentText(notice.body)
            .setStyle(NotificationCompat.BigTextStyle().bigText(notice.body))
            .setContentIntent(pending)
            .setAutoCancel(true)
            .setOnlyAlertOnce(true)
            .setVisibility(NotificationCompat.VISIBILITY_PRIVATE)
            .setCategory(NotificationCompat.CATEGORY_REMINDER)
            .build()
        // A durable occurrence ID is also the notification tag, preventing duplicates on retry.
        return try {
            manager.notify(notice.id, 0, notification)
            NotificationDeliveryResult(outcome = "posted", blockedReason = null)
        } catch (_: SecurityException) {
            // Permission may be revoked between check and notify; preserve the explicit outcome.
            NotificationDeliveryResult(outcome = "blocked", blockedReason = "security_exception")
        }
    }
}
