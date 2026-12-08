package io.wingman.app.ui

import androidx.activity.compose.BackHandler
import androidx.compose.foundation.background
import androidx.compose.foundation.layout.*
import androidx.compose.foundation.lazy.LazyColumn
import androidx.compose.foundation.lazy.items
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.text.KeyboardOptions
import androidx.compose.foundation.verticalScroll
import androidx.compose.material3.*
import androidx.compose.runtime.*
import androidx.compose.runtime.saveable.rememberSaveable
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.platform.LocalContext
import androidx.compose.ui.text.input.KeyboardCapitalization
import androidx.compose.ui.unit.dp
import androidx.lifecycle.compose.LifecycleResumeEffect
import io.wingman.app.WingmanApplication
import io.wingman.app.WingmanState
import io.wingman.app.WingmanViewModel
import io.wingman.app.background.DeviceReminderHealth
import io.wingman.app.core.CompanionTask
import io.wingman.app.core.OemGuidance
import io.wingman.app.core.ReminderHealthSummary
import java.time.Instant
import java.time.ZoneId
import java.time.format.DateTimeFormatter

private val Live = listOf("scheduled", "pending", "retrying", "running", "paused")

internal fun stateLabel(state: String) = when (state) {
    "scheduled" -> "Scheduled"; "pending" -> "Due"; "retrying" -> "Trying again"; "running" -> "Running now"
    "paused" -> "Paused"; "awaiting_acceptance" -> "Needs your confirmation"
    "completed" -> "Done"; "cancelled" -> "Cancelled"; "failed" -> "Didn’t run"
    else -> state.replace('_', ' ').replaceFirstChar { it.uppercase() }
}

@OptIn(ExperimentalLayoutApi::class)
@Composable fun RemindersScreen(
    state: WingmanState,
    vm: WingmanViewModel,
    onSettings: () -> Unit,
    onReminderHealth: (() -> Unit)? = null
) {
    val p = Wingman.palette
    val context = LocalContext.current
    var request by rememberSaveable { mutableStateOf("") }
    var cancelId by remember { mutableStateOf<String?>(null) }
    var healthOpen by rememberSaveable { mutableStateOf(false) }
    var deviceHealth by remember { mutableStateOf(DeviceReminderHealth.read(context)) }
    var healthSummary by remember { mutableStateOf<ReminderHealthSummary?>(null) }

    var resumes by remember { mutableIntStateOf(0) }
    LifecycleResumeEffect(Unit) {
        if (resumes++ > 0) {
            deviceHealth = DeviceReminderHealth.read(context)
        }
        onPauseOrDispose { }
    }
    LaunchedEffect(state.activity.size, state.tasks.size, healthOpen) {
        deviceHealth = DeviceReminderHealth.read(context)
        val repo = (context.applicationContext as? WingmanApplication)?.repository
        if (repo != null) {
            healthSummary = runCatching { repo.reminderHealth() }.getOrNull()
        }
    }

    val openHealth = {
        if (onReminderHealth != null) onReminderHealth() else healthOpen = true
    }

    if (onReminderHealth == null && healthOpen) {
        BackHandler { healthOpen = false }
        ReminderHealthRoute(
            onBack = { healthOpen = false },
            onRefresh = { vm.refresh() }
        )
        return
    }

    val reminderTasks = state.tasks.filter { it.action != "brief" }
    val live = reminderTasks.filter { it.state in Live }.sortedBy { it.nextRunAt ?: Long.MAX_VALUE }
    val past = reminderTasks.filter { it.state !in Live && it.state != "awaiting_acceptance" }
        .sortedByDescending { it.nextRunAt ?: 0L }.take(20)
    Column(Modifier.fillMaxSize().imePadding()) {
        TabHeader("Reminders", onSettings)
        LazyColumn(Modifier.fillMaxSize(), contentPadding = PaddingValues(start = Space.margin, end = Space.margin, top = Space.xs, bottom = Space.xl),
            verticalArrangement = Arrangement.spacedBy(Space.m)) {
            item {
                WingmanField(request, { request = it.take(2000) }, "What should I remind you about?", minLines = 2, maxLines = 4,
                    placeholder = "Remind me tomorrow at 9 to call the clinic",
                    keyboardOptions = KeyboardOptions(capitalization = KeyboardCapitalization.Sentences),
                    modifier = Modifier.padding(top = Space.s))
            }
            item {
                FlowRow(horizontalArrangement = Arrangement.spacedBy(Space.s), verticalArrangement = Arrangement.spacedBy(Space.s),
                    itemVerticalAlignment = Alignment.CenterVertically) {
                    PrimaryAction("Review reminder", { vm.proposeTask(request) }, enabled = request.isNotBlank() && !state.busy)
                    QuietAction("Check now", vm::checkDue, enabled = !state.busy, color = p.inkMuted)
                    QuietAction("Reminder health", openHealth, color = p.sageInk)
                }
            }
            item { Fine("Say it plainly: “in 20 minutes”, “tomorrow at 9”, or “every day at 18:30”. Android may delay reminders to save battery, and nothing runs while the phone is off.") }
            if (deviceHealth.alertsBlocked) item {
                Row(
                    Modifier.fillMaxWidth().padding(top = Space.xs).background(p.dangerWash, MaterialTheme.shapes.small)
                        .padding(start = Space.l, end = Space.xs, top = Space.xs, bottom = Space.xs),
                    verticalAlignment = Alignment.CenterVertically
                ) {
                    Column(Modifier.weight(1f).padding(vertical = Space.s)) {
                        Text("Alerts blocked", style = MaterialTheme.typography.titleMedium, color = p.ink)
                        Fine("Android is blocking Wingman notifications. Reminder results stay in Activity.")
                    }
                    QuietAction("Fix", { OemGuidance.openNotificationSettings(context) }, color = p.danger)
                }
            }
            if (state.snapshot?.settings?.proactiveEnabled != true) item {
                Row(Modifier.fillMaxWidth().padding(top = Space.s).background(p.stone, MaterialTheme.shapes.small)
                    .padding(start = Space.l, end = Space.xs, top = Space.xs, bottom = Space.xs),
                    verticalAlignment = Alignment.CenterVertically) {
                    Column(Modifier.weight(1f).padding(vertical = Space.s)) {
                        Text("Notifications are off", style = MaterialTheme.typography.titleMedium, color = p.ink)
                        Fine("Reminders still run and appear in Activity.")
                    }
                    QuietAction("Turn on", onSettings)
                }
            } else if (!deviceHealth.alertsBlocked && deviceHealth.mayBeLate) item {
                Row(
                    Modifier.fillMaxWidth().padding(top = Space.xs).background(p.stone, MaterialTheme.shapes.small)
                        .padding(start = Space.l, end = Space.xs, top = Space.xs, bottom = Space.xs),
                    verticalAlignment = Alignment.CenterVertically
                ) {
                    Column(Modifier.weight(1f).padding(vertical = Space.s)) {
                        Text("Reminders may be late", style = MaterialTheme.typography.titleMedium, color = p.ink)
                        val reason = when {
                            !deviceHealth.exactAlarmsAllowed && !deviceHealth.ignoringBatteryOptimizations ->
                                "Exact alarms and unrestricted battery are off. Using WorkManager fallback."
                            !deviceHealth.exactAlarmsAllowed ->
                                "Exact alarms are off. Using WorkManager fallback."
                            else ->
                                "Battery optimization is active for Wingman on ${deviceHealth.oemGuidance.vendorDisplayName}."
                        }
                        Fine(reason)
                    }
                    QuietAction("Reminder health", openHealth, color = p.sageInk)
                }
            }
            if ((healthSummary?.blockedCount ?: 0L) > 0L && !deviceHealth.alertsBlocked) item {
                Row(
                    Modifier.fillMaxWidth().background(p.stone, MaterialTheme.shapes.small)
                        .padding(start = Space.l, end = Space.xs, top = Space.xs, bottom = Space.xs),
                    verticalAlignment = Alignment.CenterVertically
                ) {
                    Column(Modifier.weight(1f).padding(vertical = Space.s)) {
                        Text("${healthSummary?.blockedCount} blocked alert(s) recorded", style = MaterialTheme.typography.titleMedium, color = p.ink)
                        Fine("Check Reminder health for details and phone battery settings.")
                    }
                    QuietAction("Inspect", openHealth, color = p.sageInk)
                }
            }
            if (state.needsYou.isNotEmpty()) item {
                NeedsYouPanel(
                    items = state.needsYou,
                    busy = state.busy,
                    onAccept = vm::acceptTask,
                    onReopen = vm::reopenTask,
                    onOpenReminderHealth = openHealth,
                    modifier = Modifier.padding(top = Space.s)
                )
            }
            item { SectionLabel("Upcoming", Modifier.padding(top = Space.l)) }
            if (live.isEmpty()) item {
                EmptyState("Nothing scheduled.", "Write a reminder above. You’ll see exactly when it will run before anything is saved.")
            }
            items(live, key = { it.id }) { task -> ReminderRow(task, state.busy, vm, onCancel = { cancelId = task.id }) }
            if (past.isNotEmpty()) {
                item { SectionLabel("Earlier", Modifier.padding(top = Space.l)) }
                items(past, key = { it.id }) { task -> ReminderRow(task, state.busy, vm, onCancel = {}) }
            }
        }
    }
    state.proposal?.let { proposal ->
        WingmanDialog("Does this look right?", vm::clearProposal,
            confirm = { QuietAction("Save reminder", { vm.confirmTask(); request = "" }, enabled = !state.busy) },
            dismiss = { QuietAction("Edit request", vm::clearProposal, color = p.inkMuted) }) {
            Column(Modifier.verticalScroll(rememberScrollState()), verticalArrangement = Arrangement.spacedBy(Space.m)) {
                Text(proposal.title, style = MaterialTheme.typography.titleLarge, color = p.ink)
                Column(Modifier.fillMaxWidth().background(p.stone, MaterialTheme.shapes.small).padding(Space.l),
                    verticalArrangement = Arrangement.spacedBy(Space.xs)) {
                    Text(if (proposal.recurring) "Repeats daily" else "One-time reminder", style = MaterialTheme.typography.labelMedium, color = p.sageInk)
                    Text(DateTimeFormatter.ofPattern("EEEE d MMMM, h:mm a").withZone(zoneOrDevice(proposal.timezone))
                        .format(Instant.ofEpochSecond(proposal.nextRunAt)), style = MaterialTheme.typography.titleMedium, color = p.ink)
                    Fine(proposal.timezone)
                }
                Fine("Android may deliver it a little late while the phone is idle.")
                if (proposal.recurring) Fine("When clocks change, a time that happens twice uses the first one, and a time that doesn’t exist is skipped.")
                Fine("This is a reminder on this device. It does not perform research or contact anyone.")
            }
        }
    }
    cancelId?.let { id ->
        WingmanDialog("Cancel this reminder?", { cancelId = null },
            confirm = { QuietAction("Cancel reminder", { vm.taskState(id, "cancel"); cancelId = null }, color = p.danger) },
            dismiss = { QuietAction("Keep it", { cancelId = null }) }) {
            Text("It won’t run again. What it already did stays in Activity.", style = MaterialTheme.typography.bodyMedium)
        }
    }
}

@OptIn(ExperimentalLayoutApi::class)
@Composable private fun ReminderRow(task: CompanionTask, busy: Boolean, vm: WingmanViewModel, onCancel: () -> Unit) {
    val p = Wingman.palette
    val finished = task.state !in Live
    Column(Modifier.fillMaxWidth()) {
        Hairline()
        Row(Modifier.fillMaxWidth().padding(top = Space.m), horizontalArrangement = Arrangement.spacedBy(Space.l)) {
            if (finished) Box(Modifier.width(timeColumn())) { Fine(stateLabel(task.state)) }
            else TimeStamp(task.nextRunAt, task.timezone, Modifier.width(timeColumn()))
            Column(Modifier.weight(1f), verticalArrangement = Arrangement.spacedBy(2.dp)) {
                Text(task.title, style = MaterialTheme.typography.bodyLarge, color = if (finished) p.inkMuted else p.ink)
                if (!finished) Row(verticalAlignment = Alignment.CenterVertically, horizontalArrangement = Arrangement.spacedBy(6.dp)) {
                    StatusDot(if (task.state == "paused") p.inkFaint else p.sage, size = 6.dp)
                    Fine(stateLabel(task.state) + if (task.recurring) " · Repeats daily" else "")
                }
                task.lastResult?.let { Fine(it) }
                if (!finished) FlowRow(Modifier.offset(x = (-12).dp)) {
                    if (task.state in listOf("scheduled", "pending", "retrying")) QuietAction("Pause", { vm.taskState(task.id, "pause") }, enabled = !busy)
                    if (task.state == "paused") QuietAction("Resume", { vm.taskState(task.id, "resume") }, enabled = !busy)
                    QuietAction("Cancel reminder", onCancel, enabled = !busy, color = p.inkMuted)
                }
            }
        }
        if (finished) Spacer(Modifier.height(Space.m))
    }
}
