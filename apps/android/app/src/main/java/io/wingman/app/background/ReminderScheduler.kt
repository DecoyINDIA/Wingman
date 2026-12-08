package io.wingman.app.background

import android.app.AlarmManager
import android.app.PendingIntent
import android.content.BroadcastReceiver
import android.content.Context
import android.content.Intent
import android.os.Build
import io.wingman.app.core.CompanionRepository
import io.wingman.app.core.OemGuidance
import io.wingman.app.core.OemGuidanceInfo
import java.time.Instant
import kotlinx.coroutines.CoroutineScope
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.launch
import kotlinx.coroutines.sync.Mutex
import kotlinx.coroutines.sync.withLock

enum class ScheduleMode {
    EXACT_ALARM,
    WORK_MANAGER_FALLBACK,
    IDLE
}

data class ReminderSchedulePlan(
    val mode: ScheduleMode,
    val triggerAtEpochSec: Long?,
    val delaySeconds: Long,
    val mayBeLate: Boolean
) {
    companion object {
        fun compute(
            nowEpochSec: Long,
            nextRunAtEpochSec: Long?,
            pendingCount: Int,
            exactAlarmsAllowed: Boolean
        ): ReminderSchedulePlan {
            val target = when {
                pendingCount > 0 -> nowEpochSec
                nextRunAtEpochSec != null -> nextRunAtEpochSec
                else -> return ReminderSchedulePlan(
                    mode = ScheduleMode.IDLE,
                    triggerAtEpochSec = null,
                    delaySeconds = 0L,
                    mayBeLate = !exactAlarmsAllowed
                )
            }
            val clampedTarget = target.coerceAtLeast(nowEpochSec)
            val delay = (clampedTarget - nowEpochSec).coerceAtLeast(0L)
            val mode = if (exactAlarmsAllowed) {
                ScheduleMode.EXACT_ALARM
            } else {
                ScheduleMode.WORK_MANAGER_FALLBACK
            }
            return ReminderSchedulePlan(
                mode = mode,
                triggerAtEpochSec = clampedTarget,
                delaySeconds = delay,
                mayBeLate = !exactAlarmsAllowed
            )
        }
    }
}

data class DeviceReminderHealth(
    val notificationsEnabled: Boolean,
    val notificationBlockedReason: String?,
    val exactAlarmsAllowed: Boolean,
    val ignoringBatteryOptimizations: Boolean,
    val oemGuidance: OemGuidanceInfo
) {
    val alertsBlocked: Boolean
        get() = !notificationsEnabled

    val mayBeLate: Boolean
        get() = !exactAlarmsAllowed || !ignoringBatteryOptimizations

    companion object {
        fun read(context: Context): DeviceReminderHealth {
            val blockedReason = ReminderNotifications.blockedReason(context)
            return DeviceReminderHealth(
                notificationsEnabled = blockedReason == null,
                notificationBlockedReason = blockedReason,
                exactAlarmsAllowed = ExactAlarmScheduler.canScheduleExactAlarms(context),
                ignoringBatteryOptimizations = OemGuidance.isIgnoringBatteryOptimizations(context),
                oemGuidance = OemGuidance.guidanceFor(OemGuidance.detectVendor())
            )
        }
    }
}

object ExactAlarmScheduler {
    private const val ALARM_REQUEST_CODE = 8001

    fun canScheduleExactAlarms(context: Context): Boolean =
        OemGuidance.canScheduleExactAlarms(context)

    fun schedule(context: Context, triggerAtEpochSec: Long): Boolean {
        if (!canScheduleExactAlarms(context)) {
            cancel(context)
            return false
        }
        val alarmManager = context.getSystemService(AlarmManager::class.java) ?: return false
        val pending = pendingIntent(context, create = true) ?: return false
        val triggerAtMillis = triggerAtEpochSec.coerceAtLeast(0L) * 1000L
        return try {
            alarmManager.setExactAndAllowWhileIdle(
                AlarmManager.RTC_WAKEUP,
                triggerAtMillis,
                pending
            )
            true
        } catch (_: SecurityException) {
            false
        }
    }

    fun cancel(context: Context) {
        val alarmManager = context.getSystemService(AlarmManager::class.java) ?: return
        val existing = pendingIntent(context, create = false) ?: return
        alarmManager.cancel(existing)
        existing.cancel()
    }

    private fun pendingIntent(context: Context, create: Boolean): PendingIntent? {
        val intent = Intent(context, ExactAlarmReceiver::class.java)
        val flags = if (create) {
            PendingIntent.FLAG_UPDATE_CURRENT or PendingIntent.FLAG_IMMUTABLE
        } else {
            PendingIntent.FLAG_NO_CREATE or PendingIntent.FLAG_IMMUTABLE
        }
        return PendingIntent.getBroadcast(context, ALARM_REQUEST_CODE, intent, flags)
    }
}

object ReminderDeliveryRunner {
    private val deliveryMutex = Mutex()

    suspend fun deliverDueAndReconcile(
        context: Context,
        repository: CompanionRepository = CompanionRepository(context),
        nowEpochSec: Long = Instant.now().epochSecond,
        fromWorker: Boolean = false,
        executingOneTime: Boolean = false
    ) {
        deliveryMutex.withLock {
            repository.syncBriefTask(nowEpochSec)
            val briefTaskIds = repository.tasks()
                .filter { it.action == "brief" }
                .mapTo(mutableSetOf()) { it.id }
            val notices = repository.runDue(nowEpochSec)
            notices.filter { it.eligible }.forEach { notice ->
                val openScreen = if (notice.taskId in briefTaskIds) "Companion" else "Tasks"
                val result = ReminderNotifications.showWithDetail(context, notice, openScreen)
                repository.recordNotificationOutcome(
                    id = notice.id,
                    outcome = result.outcome,
                    blockedReason = result.blockedReason,
                    deliveredAt = Instant.now().epochSecond
                )
            }
        }
        ReminderScheduling.reconcile(
            context = context,
            repository = repository,
            fromWorker = fromWorker,
            executingOneTime = executingOneTime
        )
    }
}

class ExactAlarmReceiver : BroadcastReceiver() {
    override fun onReceive(context: Context, intent: Intent?) {
        val pendingResult = goAsync()
        val appContext = context.applicationContext
        CoroutineScope(Dispatchers.IO).launch {
            try {
                ReminderDeliveryRunner.deliverDueAndReconcile(appContext)
            } catch (_: Exception) {
                // WorkManager periodic sweep remains armed as durable recovery fallback.
            } finally {
                pendingResult.finish()
            }
        }
    }
}
