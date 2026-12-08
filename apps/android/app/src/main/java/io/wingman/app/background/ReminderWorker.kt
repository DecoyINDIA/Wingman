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
import io.wingman.app.core.CompanionTask
import io.wingman.app.core.Notice
import java.time.Instant
import java.util.concurrent.TimeUnit
import kotlinx.coroutines.CancellationException
import kotlinx.coroutines.sync.Mutex
import kotlinx.coroutines.sync.withLock

class ReminderWorker(context: Context, params: WorkerParameters) : CoroutineWorker(context, params) {
    override suspend fun doWork(): Result {
        return try {
            val repository = CompanionRepository(applicationContext)
            val now = Instant.now().epochSecond
            repository.syncBriefTask(now)
            val briefTaskIds = repository.tasks().filter { it.action == "brief" }.mapTo(mutableSetOf()) { it.id }
            val notices = repository.runDue(now)
            notices.filter { it.eligible }.forEach {
                val openScreen = if (it.taskId in briefTaskIds) "Companion" else "Tasks"
                val outcome = ReminderNotifications.show(applicationContext, it, openScreen)
                repository.acknowledgeNotice(it.id, outcome)
            }
            ReminderScheduling.reconcile(applicationContext, repository, fromWorker = true,
                executingOneTime = tags.contains(ReminderScheduling.ONE_TIME_TAG))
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
    private val schedulingMutex = Mutex()
    suspend fun reconcile(
        context: Context, repository: CompanionRepository,
        fromWorker: Boolean = false, executingOneTime: Boolean = false
    ) = schedulingMutex.withLock {
        // Read inside the scheduling mutex. Passing an old UI snapshot could recreate an idle sweep
        // after the worker has completed the last task, or cancel a newly created task's wake-up.
        val snapshot = repository.snapshot()
        val active = repository.tasks().filter { it.state in setOf("scheduled", "pending", "retrying", "running") }
        // A zero daily limit requires an explicit settings change before delivery can resume.
        // Keep the durable queue, but do not wake an otherwise idle app just to reject it again.
        val pending = if (snapshot.settings.proactiveEnabled && snapshot.settings.dailyLimit > 0)
            snapshot.pendingNotificationCount else 0
        val manager = WorkManager.getInstance(context)
        if (!needsWork(active.size, pending)) {
            // Let the currently executing one-time worker finish naturally after the durable ack.
            if (!executingOneTime) manager.cancelUniqueWork(ONE_TIME_TAG).await()
            // Cancel the periodic worker last, because it may be the caller of this method.
            manager.cancelUniqueWork("wingman-reminder-sweep").await()
            return@withLock
        }
        manager.enqueueUniquePeriodicWork(
            "wingman-reminder-sweep", ExistingPeriodicWorkPolicy.KEEP,
            PeriodicWorkRequestBuilder<ReminderWorker>(15, TimeUnit.MINUTES).build()).await()
        if (fromWorker) return@withLock
        val next = if (pending > 0) Instant.now().epochSecond
            else active.mapNotNull { it.nextRunAt }.minOrNull() ?: return@withLock
        val delay = (next - Instant.now().epochSecond).coerceAtLeast(0)
        manager.enqueueUniqueWork(ONE_TIME_TAG, ExistingWorkPolicy.REPLACE,
            OneTimeWorkRequestBuilder<ReminderWorker>().addTag(ONE_TIME_TAG)
                .setInitialDelay(delay, TimeUnit.SECONDS).build()).await()
    }
    internal fun needsWork(runnableTaskCount: Int, pendingNotificationCount: Int) =
        runnableTaskCount > 0 || pendingNotificationCount > 0
}

object ReminderNotifications {
    private const val CHANNEL = "wingman_reminders"
    fun permitted(context: Context): Boolean =
        (Build.VERSION.SDK_INT < 33 || ContextCompat.checkSelfPermission(
            context, Manifest.permission.POST_NOTIFICATIONS) == PackageManager.PERMISSION_GRANTED) &&
            NotificationManagerCompat.from(context).areNotificationsEnabled()

    fun show(context: Context, notice: Notice, openScreen: String = "Tasks"): String {
        if (!permitted(context)) return "permission_denied"
        val manager = context.getSystemService(NotificationManager::class.java)
        manager.createNotificationChannel(NotificationChannel(CHANNEL,
            context.getString(R.string.reminders_channel_name), NotificationManager.IMPORTANCE_DEFAULT).apply {
            description = context.getString(R.string.reminders_channel_description)
        })
        if (manager.getNotificationChannel(CHANNEL)?.importance == NotificationManager.IMPORTANCE_NONE) {
            return "permission_denied"
        }
        val intent = Intent(context, MainActivity::class.java).putExtra("open_screen", openScreen)
        val requestCode = if (openScreen == "Companion") 1 else 0
        val pending = PendingIntent.getActivity(context, requestCode, intent,
            PendingIntent.FLAG_UPDATE_CURRENT or PendingIntent.FLAG_IMMUTABLE)
        val notification = NotificationCompat.Builder(context, CHANNEL)
            .setSmallIcon(R.drawable.ic_notification).setContentTitle(notice.title)
            .setContentText(notice.body).setStyle(NotificationCompat.BigTextStyle().bigText(notice.body))
            .setContentIntent(pending).setAutoCancel(true).setOnlyAlertOnce(true)
            .setVisibility(NotificationCompat.VISIBILITY_PRIVATE)
            .setCategory(NotificationCompat.CATEGORY_REMINDER).build()
        // A durable occurrence ID is also the notification tag, preventing duplicates on retry.
        return try {
            manager.notify(notice.id, 0, notification)
            "posted"
        } catch (_: SecurityException) {
            // Permission may be revoked between check and notify; preserve the explicit outcome.
            "permission_denied"
        }
    }
}
