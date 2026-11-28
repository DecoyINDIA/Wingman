package io.wingman.app.ui

import androidx.compose.foundation.clickable
import androidx.compose.foundation.layout.*
import androidx.compose.foundation.lazy.LazyColumn
import androidx.compose.foundation.lazy.items
import androidx.compose.material3.*
import androidx.compose.runtime.*
import androidx.compose.runtime.saveable.rememberSaveable
import androidx.compose.ui.Modifier
import androidx.compose.ui.unit.dp
import io.wingman.app.WingmanState
import io.wingman.app.WingmanViewModel
import io.wingman.app.core.formatMoment
import java.time.LocalTime

@Composable fun WelcomeScreen(state: WingmanState, vm: WingmanViewModel) {
    var name by rememberSaveable { mutableStateOf("Wingman") }
    var personality by rememberSaveable { mutableStateOf("Calm, thoughtful and practical") }
    var instructions by rememberSaveable { mutableStateOf("") }
    LazyColumn(Modifier.fillMaxSize().imePadding(), contentPadding = PaddingValues(28.dp),
        verticalArrangement = Arrangement.spacedBy(22.dp)) {
        item { Spacer(Modifier.height(28.dp)); WingMark(Modifier.size(72.dp)) }
        item { Text("One companion.\nOn your terms.", style = MaterialTheme.typography.displayLarge) }
        item { Muted("A place for your conversations, what matters to you, and the things you mean to do.") }
        item { OutlinedTextField(name, { name = it.take(80) }, label = { Text("Your companion’s name") },
            modifier = Modifier.fillMaxWidth(), singleLine = true) }
        item { OutlinedTextField(personality, { personality = it.take(500) },
            label = { Text("How should your companion show up?") }, modifier = Modifier.fillMaxWidth(), minLines = 2) }
        item { OutlinedTextField(instructions, { instructions = it.take(4000) }, label = { Text("Anything else to keep in mind?") },
            supportingText = { Text("Optional permanent instructions. You can change these later.") },
            modifier = Modifier.fillMaxWidth(), minLines = 2, maxLines = 5) }
        item { Button(onClick = { vm.createCompanion(name, personality, instructions) },
            enabled = name.isNotBlank() && personality.isNotBlank() && !state.busy,
            modifier = Modifier.fillMaxWidth().heightIn(min = 54.dp)) {
            if (state.busy) CircularProgressIndicator(Modifier.size(20.dp), strokeWidth = 2.dp)
            else Text("Create my companion")
        } }
        item { Muted("Start on this device, without an account. Connect your own AI API key in Settings when you’re ready to talk.") }
        item { Text("ONE COMPANION. ANY INTELLIGENCE.", style = MaterialTheme.typography.labelSmall,
            color = MaterialTheme.colorScheme.primary) }
    }
}

@Composable fun HomeScreen(
    state: WingmanState, onChat: () -> Unit, onSettings: () -> Unit,
    onTasks: () -> Unit, onActivity: () -> Unit, onConversation: (String) -> Unit
) {
    val companion = state.snapshot?.companion ?: return
    val greeting = when (LocalTime.now().hour) { in 5..11 -> "Good morning."; in 12..16 -> "Good afternoon."; else -> "Good evening." }
    LazyColumn(Modifier.fillMaxSize(), contentPadding = PaddingValues(24.dp),
        verticalArrangement = Arrangement.spacedBy(24.dp)) {
        item {
            Column(verticalArrangement = Arrangement.spacedBy(14.dp)) {
                Text(greeting, style = MaterialTheme.typography.headlineLarge)
                Text("What would help\nyou today?", style = MaterialTheme.typography.displayLarge)
                Muted(companion.name + " is here. Your memories stay with your companion, even when you change AI providers.")
                Button(onClick = onChat, Modifier.heightIn(min = 52.dp)) { Text("Talk to " + companion.name) }
            }
        }
        if (!state.connected || state.snapshot.settings.remoteAiEnabled.not()) item {
            Panel {
                Text("Your companion is ready.", style = MaterialTheme.typography.titleMedium)
                Muted("Connect your own AI provider to start a conversation. Memory and reminders work on this device.")
                TextButton(onClick = onSettings) { Text("Connect an AI provider") }
            }
        }
        state.snapshot.conversations.firstOrNull()?.let { conversation -> item {
            Panel(Modifier.clickable { onConversation(conversation.id) }) {
                Text("PICK UP WHERE YOU LEFT OFF", style = MaterialTheme.typography.labelSmall, color = MaterialTheme.colorScheme.primary)
                Text(conversation.title, style = MaterialTheme.typography.titleLarge)
                Muted(formatMoment(conversation.updatedAt))
            }
        } }
        item { SectionTitle("On your mind") }
        item {
            Row(horizontalArrangement = Arrangement.spacedBy(12.dp), modifier = Modifier.fillMaxWidth()) {
                Surface(Modifier.weight(1f), shape = MaterialTheme.shapes.large, color = MaterialTheme.colorScheme.primaryContainer) {
                    Column(Modifier.padding(20.dp)) {
                        Text(state.snapshot.memoryCount.toString(), style = MaterialTheme.typography.headlineLarge)
                        Muted("saved memories")
                    }
                }
                Surface(Modifier.weight(1f).clickable(onClick = onTasks), shape = MaterialTheme.shapes.large,
                    color = MaterialTheme.colorScheme.secondaryContainer) {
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
                Panel(Modifier.clickable(onClick = onTasks)) {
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
        item { Text("What happened,\nand when.", style = MaterialTheme.typography.headlineLarge) }
        item { Muted("A record of real actions and outcomes. Your private conversations and API keys aren’t included in activity summaries.") }
        if (state.activity.isEmpty()) item { Panel { Muted("No activity yet. Saved memories and reminder results will appear here.") } }
        items(state.activity, key = { it.id }) { event ->
            Panel {
                Text(event.kind.replace('_', ' '), style = MaterialTheme.typography.labelMedium, color = MaterialTheme.colorScheme.primary)
                Text(event.summary)
                Muted(formatMoment(event.createdAt))
            }
        }
    }
}
