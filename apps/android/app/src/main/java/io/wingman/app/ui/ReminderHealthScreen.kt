package io.wingman.app.ui

import androidx.compose.foundation.background
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.ExperimentalLayoutApi
import androidx.compose.foundation.layout.FlowRow
import androidx.compose.foundation.layout.PaddingValues
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.offset
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.lazy.LazyColumn
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.verticalScroll
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableIntStateOf
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.platform.LocalContext
import androidx.compose.ui.unit.dp
import androidx.lifecycle.compose.LifecycleResumeEffect
import io.wingman.app.WingmanApplication
import io.wingman.app.background.DeviceReminderHealth
import io.wingman.app.core.CompanionRepository
import io.wingman.app.core.DiagnosticsReport
import io.wingman.app.core.OemGuidance
import io.wingman.app.core.RedactedDiagnosticsSummary
import io.wingman.app.core.ReminderHealthSummary

const val ReminderHealthDestination = "ReminderHealth"

@Composable
fun ReminderHealthRoute(
    onBack: () -> Unit,
    repository: CompanionRepository? = null,
    onRefresh: (() -> Unit)? = null
) {
    val context = LocalContext.current
    val repo = remember(context, repository) {
        repository ?: (context.applicationContext as? WingmanApplication)?.repository
            ?: CompanionRepository(context.applicationContext)
    }
    var refreshTick by remember { mutableIntStateOf(0) }
    var deviceHealth by remember { mutableStateOf(DeviceReminderHealth.read(context)) }
    var coreDiagnostics by remember { mutableStateOf<RedactedDiagnosticsSummary?>(null) }
    var statusNotice by remember { mutableStateOf<String?>(null) }

    var resumes by remember { mutableIntStateOf(0) }
    LifecycleResumeEffect(Unit) {
        if (resumes++ > 0) {
            deviceHealth = DeviceReminderHealth.read(context)
            refreshTick += 1
            onRefresh?.invoke()
        }
        onPauseOrDispose { }
    }

    LaunchedEffect(refreshTick) {
        deviceHealth = DeviceReminderHealth.read(context)
        coreDiagnostics = runCatching { repo.redactedDiagnostics() }.getOrNull()
    }

    val buildReport = {
        val summary = coreDiagnostics ?: RedactedDiagnosticsSummary(
            schemaVersion = 2,
            coreVersion = "unknown",
            memoryCount = 0,
            conversationCount = 0,
            proactiveEnabled = true,
            quietHoursConfigured = false,
            dailyNotificationLimit = 3,
            briefEnabled = false,
            remoteAiEnabled = false,
            freeOnly = true,
            reminderHealth = ReminderHealthSummary()
        )
        DiagnosticsReport.buildRedactedReport(
            DiagnosticsReport.fromDeviceAndCore(
                context = context,
                notificationsEnabled = deviceHealth.notificationsEnabled,
                notificationBlockedReason = deviceHealth.notificationBlockedReason,
                exactAlarmsAllowed = deviceHealth.exactAlarmsAllowed,
                ignoringBatteryOptimizations = deviceHealth.ignoringBatteryOptimizations,
                coreDiagnostics = summary
            )
        )
    }

    ReminderHealthScreen(
        deviceStatus = deviceHealth,
        health = coreDiagnostics?.reminderHealth,
        statusNotice = statusNotice,
        reportPreviewProvider = buildReport,
        onBack = onBack,
        onFixNotifications = {
            if (!OemGuidance.openNotificationSettings(context)) {
                statusNotice = "Open Android Settings -> Apps -> Wingman -> Notifications."
            }
        },
        onFixExactAlarm = {
            if (!OemGuidance.openExactAlarmSettings(context)) {
                statusNotice = "Open Android Settings -> Apps -> Wingman -> Alarms & reminders."
            }
        },
        onFixBattery = {
            if (!OemGuidance.openBatteryOptimizationSettings(context)) {
                statusNotice = "Open Android Settings -> Battery -> Unrestricted for Wingman."
            }
        },
        onOpenOemAutostart = {
            if (!OemGuidance.openOemAutostartOrBatterySettings(context, deviceHealth.oemGuidance.vendor)) {
                statusNotice = "Follow the steps above in your phone’s Battery and Autostart settings."
            }
        },
        onReportProblem = {
            val report = buildReport()
            if (!DiagnosticsReport.launchShareSheet(context, report)) {
                statusNotice = "No share app is available on this device."
            }
        }
    )
}

@OptIn(ExperimentalLayoutApi::class)
@Composable
fun ReminderHealthScreen(
    deviceStatus: DeviceReminderHealth,
    health: ReminderHealthSummary?,
    statusNotice: String? = null,
    reportPreviewProvider: (() -> String)? = null,
    onBack: () -> Unit,
    onFixNotifications: () -> Unit,
    onFixExactAlarm: () -> Unit,
    onFixBattery: () -> Unit,
    onOpenOemAutostart: () -> Unit,
    onReportProblem: () -> Unit
) {
    val p = Wingman.palette
    var previewText by remember { mutableStateOf<String?>(null) }

    Column(Modifier.fillMaxSize()) {
        Row(
            Modifier
                .fillMaxWidth()
                .padding(start = Space.xs, end = Space.margin, top = Space.m, bottom = Space.xs),
            verticalAlignment = Alignment.CenterVertically
        ) {
            GlyphButton(Glyphs.Back, "Back", onBack)
            ScreenTitle("Reminder health", Modifier.padding(start = Space.xs))
        }

        LazyColumn(
            modifier = Modifier.fillMaxSize(),
            contentPadding = PaddingValues(
                start = Space.margin,
                end = Space.margin,
                top = Space.s,
                bottom = Space.xxl
            ),
            verticalArrangement = Arrangement.spacedBy(Space.m)
        ) {
            item {
                Muted("Reminders run locally on this phone. Android and your phone maker’s battery manager decide timing, so reminders are never guaranteed to arrive on the exact second.")
            }

            if (statusNotice != null) {
                item {
                    Row(
                        Modifier
                            .fillMaxWidth()
                            .background(p.stone, MaterialTheme.shapes.small)
                            .padding(Space.l),
                        verticalAlignment = Alignment.CenterVertically
                    ) {
                        Fine(statusNotice, color = p.ink)
                    }
                }
            }

            item { Group("This phone’s settings") }
            item {
                Panel {
                    HealthCheckRow(
                        title = "Notifications",
                        statusLabel = if (deviceStatus.notificationsEnabled) "On" else "Blocked",
                        detail = if (deviceStatus.notificationsEnabled) {
                            "Wingman can post reminder alerts."
                        } else {
                            "Alerts are blocked (${deviceStatus.notificationBlockedReason ?: "notifications_disabled"}). Due reminders still appear in Activity."
                        },
                        healthy = deviceStatus.notificationsEnabled,
                        danger = !deviceStatus.notificationsEnabled,
                        actionLabel = if (deviceStatus.notificationsEnabled) "Review" else "Fix",
                        onAction = onFixNotifications
                    )
                    Hairline()
                    HealthCheckRow(
                        title = "Exact alarms",
                        statusLabel = if (deviceStatus.exactAlarmsAllowed) "Allowed" else "May be late",
                        detail = if (deviceStatus.exactAlarmsAllowed) {
                            "Wingman can schedule exact wake-ups for reminders."
                        } else {
                            "Using WorkManager fallback. Reminders may be delayed while the phone is idle."
                        },
                        healthy = deviceStatus.exactAlarmsAllowed,
                        danger = false,
                        actionLabel = if (deviceStatus.exactAlarmsAllowed) "Review" else "Fix",
                        onAction = onFixExactAlarm
                    )
                    Hairline()
                    HealthCheckRow(
                        title = "Battery optimization",
                        statusLabel = if (deviceStatus.ignoringBatteryOptimizations) "Unrestricted" else "Restricted",
                        detail = if (deviceStatus.ignoringBatteryOptimizations) {
                            "Android won’t throttle Wingman’s reminder wake-ups for battery saving."
                        } else {
                            "Battery optimization may defer reminders during Doze."
                        },
                        healthy = deviceStatus.ignoringBatteryOptimizations,
                        danger = false,
                        actionLabel = if (deviceStatus.ignoringBatteryOptimizations) "Review" else "Fix",
                        onAction = onFixBattery
                    )
                }
            }

            item { Group("Battery & autostart (${deviceStatus.oemGuidance.vendorDisplayName})") }
            item {
                Panel {
                    Muted(deviceStatus.oemGuidance.summary)
                    deviceStatus.oemGuidance.steps.forEachIndexed { index, step ->
                        Fine("${index + 1}. $step", color = p.ink)
                    }
                    StoneAction("Open battery & autostart settings", onOpenOemAutostart)
                }
            }

            item { Group("Delivery on this phone") }
            item {
                Panel {
                    val summary = health ?: ReminderHealthSummary()
                    Row(
                        Modifier.fillMaxWidth(),
                        horizontalArrangement = Arrangement.SpaceBetween
                    ) {
                        Column(Modifier.weight(1f)) {
                            Text("${summary.postedCount}", style = MaterialTheme.typography.headlineSmall, color = p.ink)
                            Fine("Delivered")
                        }
                        Column(Modifier.weight(1f)) {
                            Text(
                                "${summary.blockedCount}",
                                style = MaterialTheme.typography.headlineSmall,
                                color = if (summary.blockedCount > 0) p.danger else p.ink
                            )
                            Fine("Blocked")
                        }
                        Column(Modifier.weight(1f)) {
                            Text("${summary.suppressedCount}", style = MaterialTheme.typography.headlineSmall, color = p.ink)
                            Fine("Quiet / capped")
                        }
                    }
                    summary.lastBlockedReason?.let { reason ->
                        Fine("Last blocked reason: $reason", color = p.danger)
                    }
                    Hairline()
                    if (summary.latenessSampleCount == 0L) {
                        Fine("No delivered reminders recorded on this phone yet.")
                    } else {
                        Text("Measured lateness (on this phone only)", style = MaterialTheme.typography.titleSmall, color = p.ink)
                        Fine(
                            "Within 2 min: ${summary.within2mCount} · 2–15 min: ${summary.within15mCount} · Over 15 min: ${summary.over15mCount}",
                            color = p.ink
                        )
                        Fine(
                            "Last: ${formatLateness(summary.lastLatenessSeconds)} · Max: ${formatLateness(summary.maxLatenessSeconds)} · Avg: ${formatLateness(summary.avgLatenessSeconds)}"
                        )
                    }
                    Fine("Numbers above reflect this phone only, never other phones.")
                }
            }

            item { Group("Report a problem") }
            item {
                Panel {
                    Muted("Share a redacted diagnostics summary via your chosen app. It includes app and Android version, phone model, permission states, and reminder lateness counts — never conversations, memories, or reminder text.")
                    FlowRow(
                        horizontalArrangement = Arrangement.spacedBy(Space.s),
                        verticalArrangement = Arrangement.spacedBy(Space.s)
                    ) {
                        PrimaryAction("Report a problem", onReportProblem)
                        if (reportPreviewProvider != null) {
                            QuietAction("Preview report", { previewText = reportPreviewProvider() }, color = p.sageInk)
                        }
                    }
                }
            }
        }
    }

    previewText?.let { text ->
        WingmanDialog(
            title = "Redacted diagnostics",
            onDismiss = { previewText = null },
            confirm = { QuietAction("Send via share sheet", { previewText = null; onReportProblem() }) },
            dismiss = { QuietAction("Close", { previewText = null }, color = p.inkMuted) }
        ) {
            Column(Modifier.verticalScroll(rememberScrollState())) {
                Fine(text, color = p.ink)
            }
        }
    }
}

@Composable
private fun HealthCheckRow(
    title: String,
    statusLabel: String,
    detail: String,
    healthy: Boolean,
    danger: Boolean,
    actionLabel: String,
    onAction: () -> Unit
) {
    val p = Wingman.palette
    Row(
        Modifier.fillMaxWidth(),
        verticalAlignment = Alignment.CenterVertically,
        horizontalArrangement = Arrangement.spacedBy(Space.m)
    ) {
        Column(Modifier.weight(1f), verticalArrangement = Arrangement.spacedBy(2.dp)) {
            Row(
                verticalAlignment = Alignment.CenterVertically,
                horizontalArrangement = Arrangement.spacedBy(Space.s)
            ) {
                StatusDot(
                    color = when {
                        healthy -> p.sage
                        danger -> p.danger
                        else -> p.inkFaint
                    }
                )
                // The title yields width so the status label is never squeezed to zero on narrow rows.
                Text(title, Modifier.weight(1f, fill = false), style = MaterialTheme.typography.titleMedium, color = p.ink)
                Fine(
                    statusLabel,
                    color = when {
                        healthy -> p.sageInk
                        danger -> p.danger
                        else -> p.inkMuted
                    }
                )
            }
            Fine(detail)
        }
        QuietAction(actionLabel, onAction, Modifier.offset(x = 8.dp), color = p.sageInk)
    }
}

private fun formatLateness(seconds: Long?): String {
    if (seconds == null) return "—"
    return when {
        seconds < 60 -> "${seconds}s"
        seconds < 3600 -> "${seconds / 60}m ${seconds % 60}s"
        else -> "${seconds / 3600}h ${(seconds % 3600) / 60}m"
    }
}
