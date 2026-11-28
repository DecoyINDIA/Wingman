package io.wingman.app.ui

import androidx.compose.foundation.layout.*
import androidx.compose.foundation.lazy.LazyColumn
import androidx.compose.foundation.lazy.items
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.verticalScroll
import androidx.compose.material3.*
import androidx.compose.runtime.*
import androidx.compose.runtime.saveable.rememberSaveable
import androidx.compose.ui.Modifier
import androidx.compose.ui.unit.dp
import io.wingman.app.WingmanState
import io.wingman.app.WingmanViewModel
import io.wingman.app.core.formatMoment

@OptIn(ExperimentalLayoutApi::class)
@Composable fun TasksScreen(state: WingmanState, vm: WingmanViewModel) {
    var request by rememberSaveable { mutableStateOf("") }
    var cancelId by remember { mutableStateOf<String?>(null) }
    LazyColumn(Modifier.fillMaxSize().imePadding(), contentPadding = PaddingValues(24.dp),
        verticalArrangement = Arrangement.spacedBy(20.dp)) {
        item { PageHeading("Reminders", "Set a reminder in your own words and review its schedule before saving.") }
        item { OutlinedTextField(request, { request = it.take(2000) }, Modifier.fillMaxWidth(),
            label = { Text("What should I remind you about?") }, minLines = 2,
            placeholder = { Text("Remind me in 10 minutes to stretch") }) }
        item {
            FlowRow(horizontalArrangement = Arrangement.spacedBy(8.dp)) {
                Button(onClick = { vm.proposeTask(request) }, enabled = request.isNotBlank() && !state.busy) { Text("Review reminder") }
                TextButton(onClick = vm::checkDue, enabled = !state.busy) { Text("Check due") }
            }
        }
        item { Muted("Also try: “Remind me every day at 18:30 to review my day.” Device reminders can be delayed by battery restrictions and cannot run while your phone is off.") }
        if (state.snapshot?.settings?.proactiveEnabled != true) item { Panel {
            Text("Reminder notifications are off.", style = MaterialTheme.typography.titleMedium)
            Muted("Results still appear in Activity. Enable reminder notifications in Settings to receive alerts.")
        } }
        item { SectionTitle("Scheduled reminders") }
        if (state.tasks.isEmpty()) item { Panel { Muted("No reminders yet.") } }
        items(state.tasks, key = { it.id }) { task ->
            RecordEntry {
                Text(task.title, style = MaterialTheme.typography.titleLarge)
                Text(task.state.replace('_', ' ').replaceFirstChar { it.uppercase() },
                    style = MaterialTheme.typography.labelLarge, color = MaterialTheme.colorScheme.primary)
                if (task.state !in listOf("completed", "cancelled", "failed")) {
                    Muted(formatMoment(task.nextRunAt, task.timezone) + " · " + task.timezone + if (task.recurring) " · Daily" else "")
                }
                task.lastResult?.let { Muted(it) }
                FlowRow(horizontalArrangement = Arrangement.spacedBy(8.dp)) {
                    if (task.state in listOf("scheduled", "pending", "retrying")) TextButton(
                        onClick = { vm.taskState(task.id, "pause") }, enabled = !state.busy) { Text("Pause") }
                    if (task.state == "paused") TextButton(
                        onClick = { vm.taskState(task.id, "resume") }, enabled = !state.busy) { Text("Resume") }
                    if (task.state !in listOf("completed", "cancelled", "failed")) TextButton(
                        onClick = { cancelId = task.id }, enabled = !state.busy) { Text("Cancel reminder") }
                }
            }
        }
    }
    state.proposal?.let { proposal ->
        AlertDialog(onDismissRequest = vm::clearProposal, title = { Text("Does this look right?") },
            text = { Column(Modifier.verticalScroll(rememberScrollState()), verticalArrangement = Arrangement.spacedBy(12.dp)) {
                Text(proposal.title, style = MaterialTheme.typography.titleMedium)
                Text(if (proposal.recurring) "Repeats daily" else "One-time reminder",
                    style = MaterialTheme.typography.labelLarge, color = MaterialTheme.colorScheme.primary)
                Text("Next: " + formatMoment(proposal.nextRunAt, proposal.timezone), style = MaterialTheme.typography.bodyLarge)
                Muted(proposal.timezone + " · Delivery may be delayed while the device is idle.")
                if (proposal.recurring) Muted("When clocks change, a time that occurs twice uses the first occurrence. A time that doesn’t occur is skipped.")
                Muted("This is a reminder on this device. It does not perform research or contact anyone.")
            } },
            confirmButton = { TextButton(onClick = { vm.confirmTask(); request = "" }, enabled = !state.busy) { Text("Save reminder") } },
            dismissButton = { TextButton(onClick = vm::clearProposal) { Text("Edit request") } })
    }
    cancelId?.let { id ->
        AlertDialog(onDismissRequest = { cancelId = null }, title = { Text("Cancel this reminder?") },
            text = { Text("Future runs will stop. Its past activity stays available.") },
            confirmButton = { TextButton(onClick = { vm.taskState(id, "cancel"); cancelId = null }) { Text("Cancel reminder") } },
            dismissButton = { TextButton(onClick = { cancelId = null }) { Text("Keep it") } })
    }
}
