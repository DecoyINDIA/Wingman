package io.wingman.app.ui

import androidx.compose.foundation.clickable
import androidx.compose.foundation.layout.*
import androidx.compose.foundation.lazy.LazyColumn
import androidx.compose.foundation.lazy.items
import androidx.compose.material3.*
import androidx.compose.runtime.*
import androidx.compose.runtime.saveable.rememberSaveable
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.semantics.Role
import androidx.compose.ui.unit.dp
import io.wingman.app.WingmanState
import io.wingman.app.WingmanViewModel
import io.wingman.app.core.formatMoment
import java.time.LocalTime

@Composable fun WelcomeScreen(state: WingmanState, vm: WingmanViewModel, mark: Modifier) {
    var name by rememberSaveable { mutableStateOf("Wingman") }
    var personality by rememberSaveable { mutableStateOf("Calm, thoughtful and practical") }
    var instructions by rememberSaveable { mutableStateOf("") }
    LazyColumn(Modifier.fillMaxSize().imePadding(), contentPadding = PaddingValues(horizontal = 24.dp, vertical = 16.dp),
        verticalArrangement = Arrangement.spacedBy(12.dp)) {
        item { CompanionIdentity("Wingman", mark) }
        item { Column(verticalArrangement = Arrangement.spacedBy(8.dp)) {
            DisplayHeading("One companion.\nOn your terms.")
            Muted("Name your companion and decide how you’d like it to help.")
        } }
        item { OutlinedTextField(name, { name = it.take(80) }, label = { Text("Your companion’s name") },
            modifier = Modifier.fillMaxWidth(), singleLine = true) }
        item { OutlinedTextField(personality, { personality = it.take(500) },
            label = { Text("How should your companion show up?") }, modifier = Modifier.fillMaxWidth(), maxLines = 3) }
        item { OutlinedTextField(instructions, { instructions = it.take(4000) }, label = { Text("Permanent instructions") },
            supportingText = { Text("Optional. You can change these later.") },
            modifier = Modifier.fillMaxWidth(), maxLines = 5) }
        item { Button(onClick = { vm.createCompanion(name, personality, instructions) },
            enabled = name.isNotBlank() && personality.isNotBlank() && !state.busy,
            colors = WingActionColors(),
            modifier = Modifier.fillMaxWidth().heightIn(min = 54.dp)) {
            Text(if (state.busy) "Creating companion…" else "Create my companion")
        } }
        item { Muted("Start on this device, without an account. Connect your own AI API key in Settings when you’re ready to talk.") }
    }
}

@OptIn(ExperimentalLayoutApi::class)
@Composable fun HomeScreen(
    state: WingmanState, mark: Modifier, onChat: () -> Unit, onSettings: () -> Unit, onMemory: () -> Unit,
    onTasks: () -> Unit, onActivity: () -> Unit, onConversation: (String) -> Unit
) {
    val companion = state.snapshot?.companion ?: return
    val canChat = state.connected && state.snapshot.settings.remoteAiEnabled
    val greeting = when (LocalTime.now().hour) { in 5..11 -> "Good morning."; in 12..16 -> "Good afternoon."; else -> "Good evening." }
    LazyColumn(Modifier.fillMaxSize(), contentPadding = PaddingValues(horizontal = 24.dp, vertical = 16.dp),
        verticalArrangement = Arrangement.spacedBy(16.dp)) {
        item {
            Column(verticalArrangement = Arrangement.spacedBy(12.dp)) {
                PresenceBand(companion.name, canChat, mark)
                Text(greeting, style = MaterialTheme.typography.labelLarge, color = MaterialTheme.colorScheme.primary)
                DisplayHeading("What would help you today?")
                if (canChat) {
                    Button(onClick = onChat, Modifier.heightIn(min = 52.dp), colors = WingActionColors()) {
                        Text("Talk to " + companion.name)
                    }
                } else {
                    Muted(if (state.connected) "Cloud AI is off. Memory and reminders still work on this device."
                        else "Connect a provider to chat. Memory and reminders already work on this device.")
                    FlowRow(horizontalArrangement = Arrangement.spacedBy(8.dp), itemVerticalAlignment = Alignment.CenterVertically) {
                        Button(onClick = onSettings, Modifier.heightIn(min = 52.dp), colors = WingActionColors()) {
                            Text(if (state.connected) "Open AI settings" else "Connect a provider")
                        }
                        TextButton(onClick = onChat) { Text("Open chat") }
                    }
                }
            }
        }
        state.snapshot.conversations.firstOrNull()?.let { conversation -> item {
            Panel(Modifier.clickable(role = Role.Button) { onConversation(conversation.id) }) {
                Text("PICK UP WHERE YOU LEFT OFF", style = MaterialTheme.typography.labelSmall, color = MaterialTheme.colorScheme.primary)
                Text(conversation.title, style = MaterialTheme.typography.titleLarge)
                Muted(formatMoment(conversation.updatedAt))
            }
        } }
        item { SectionTitle("Saved on this device") }
        item {
            Row(horizontalArrangement = Arrangement.spacedBy(12.dp), modifier = Modifier.fillMaxWidth()) {
                Surface(onClick = onMemory, modifier = Modifier.weight(1f), shape = MaterialTheme.shapes.medium,
                    color = MaterialTheme.colorScheme.surfaceContainer) {
                    Column(Modifier.padding(20.dp)) {
                        Text(state.snapshot.memoryCount.toString(), style = MaterialTheme.typography.headlineLarge)
                        Muted("saved memories")
                    }
                }
                Surface(onClick = onTasks, modifier = Modifier.weight(1f), shape = MaterialTheme.shapes.medium,
                    color = MaterialTheme.colorScheme.surfaceContainer) {
                    Column(Modifier.padding(20.dp)) {
                        Text(state.snapshot.activeTaskCount.toString(), style = MaterialTheme.typography.headlineLarge)
                        Muted("active reminders")
                    }
                }
            }
        }
        val upcoming = state.tasks.filter { it.state in listOf("scheduled", "pending", "retrying", "running") }.take(2)
        if (upcoming.isNotEmpty()) {
            item { SectionTitle("Coming up") { TextButton(onClick = onTasks) { Text("All tasks") } } }
            items(upcoming, key = { "task-" + it.id }) { task ->
                Panel(Modifier.clickable(role = Role.Button, onClick = onTasks)) {
                    Text(task.title, style = MaterialTheme.typography.titleMedium)
                    Muted(formatMoment(task.nextRunAt, task.timezone) + " · " + task.timezone)
                }
            }
        }
        item { SectionTitle("Recent activity") { TextButton(onClick = onActivity) { Text("See all") } } }
        if (state.activity.isEmpty()) item { Muted("As you work together, completed actions and useful updates will appear here.") }
        items(state.activity.take(3), key = { "activity-" + it.id }) { event ->
            Column(verticalArrangement = Arrangement.spacedBy(5.dp)) {
                Text(event.summary, style = MaterialTheme.typography.bodyMedium)
                Text(formatMoment(event.createdAt), style = MaterialTheme.typography.labelSmall,
                    color = MaterialTheme.colorScheme.onSurfaceVariant)
                HorizontalDivider(Modifier.padding(top = 10.dp))
            }
        }
    }
}

@Composable fun ActivityScreen(state: WingmanState) {
    LazyColumn(Modifier.fillMaxSize(), contentPadding = PaddingValues(24.dp), verticalArrangement = Arrangement.spacedBy(18.dp)) {
        item { PageHeading("Activity log", "Saved actions and outcomes appear here. The log excludes conversation text and API keys.") }
        if (state.activity.isEmpty()) item { Panel { Muted("No activity yet. Saved memories and reminder results will appear here.") } }
        items(state.activity, key = { it.id }) { event ->
            RecordEntry {
                Text(event.kind.replace('_', ' '), style = MaterialTheme.typography.labelMedium, color = MaterialTheme.colorScheme.primary)
                Text(event.summary)
                Muted(formatMoment(event.createdAt))
            }
        }
    }
}
