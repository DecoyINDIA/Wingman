package io.wingman.app.ui

import androidx.compose.foundation.BorderStroke
import androidx.compose.foundation.layout.*
import androidx.compose.foundation.lazy.LazyColumn
import androidx.compose.foundation.lazy.items
import androidx.compose.foundation.lazy.rememberLazyListState
import androidx.compose.foundation.text.KeyboardActions
import androidx.compose.foundation.text.KeyboardOptions
import androidx.compose.foundation.text.selection.SelectionContainer
import androidx.compose.material.icons.Icons
import androidx.compose.material.icons.filled.Add
import androidx.compose.material.icons.filled.Close
import androidx.compose.material.icons.automirrored.filled.Send
import androidx.compose.material3.*
import androidx.compose.runtime.*
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.semantics.LiveRegionMode
import androidx.compose.ui.semantics.liveRegion
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.text.input.ImeAction
import androidx.compose.ui.unit.dp
import androidx.lifecycle.compose.collectAsStateWithLifecycle
import io.wingman.app.WingmanState
import io.wingman.app.WingmanViewModel
import io.wingman.app.core.ChatMessage
import io.wingman.app.core.formatMoment

@OptIn(ExperimentalMaterial3Api::class)
@Composable fun ConversationScreen(state: WingmanState, vm: WingmanViewModel, mark: Modifier, onSettings: () -> Unit) {
    val draft by vm.composer.collectAsStateWithLifecycle()
    var historyOpen by remember { mutableStateOf(false) }
    val listState = rememberLazyListState()
    val companion = state.snapshot?.companion?.name ?: "Wingman"
    val readyToChat = state.connected && state.snapshot?.settings?.remoteAiEnabled == true
    val canSend = readyToChat && draft.isNotBlank() && !state.busy && !state.sending
    LaunchedEffect(state.conversationId, state.messages.lastOrNull()?.id) {
        if (state.messages.isNotEmpty()) listState.scrollToItem(0)
    }
    Column(Modifier.fillMaxSize().imePadding()) {
        Row(Modifier.fillMaxWidth().padding(horizontal = 20.dp, vertical = 8.dp), verticalAlignment = Alignment.CenterVertically,
            horizontalArrangement = Arrangement.spacedBy(8.dp)) {
            Column(Modifier.weight(1f)) {
                if (state.messages.isNotEmpty() || state.sending) Text(companion, style = MaterialTheme.typography.titleMedium)
                Text(when {
                    readyToChat -> state.connectionModel
                    state.connected -> "Cloud AI is off"
                    else -> "Provider disconnected"
                },
                    style = MaterialTheme.typography.labelSmall, color = MaterialTheme.colorScheme.onSurfaceVariant,
                    maxLines = 2)
            }
            TextButton(onClick = { historyOpen = true }, enabled = !state.sending) { Text("History") }
            IconButton(onClick = vm::newConversation, enabled = !state.busy && !state.sending) { Icon(Icons.Default.Add, "New conversation") }
        }
        if (state.messages.isEmpty() && !state.sending) {
            LazyColumn(Modifier.weight(1f).fillMaxWidth(), contentPadding = PaddingValues(24.dp),
                verticalArrangement = Arrangement.spacedBy(20.dp, Alignment.CenterVertically)) {
                item { PresenceBand(companion, readyToChat, mark) }
                item { PageHeading("A place to think together.",
                    when {
                        readyToChat -> "Ask a question or talk through an idea."
                        state.connected -> "Turn on Cloud AI in Settings to send a message."
                        else -> "Connect an AI provider to start a conversation."
                    }) }
            }
        } else {
            LazyColumn(Modifier.weight(1f).fillMaxWidth(), state = listState, reverseLayout = true,
                contentPadding = PaddingValues(horizontal = 24.dp, vertical = 20.dp),
                verticalArrangement = Arrangement.spacedBy(24.dp)) {
                if (state.sending) item(key = "live-stream") {
                    Column(verticalArrangement = Arrangement.spacedBy(8.dp)) {
                        Text(companion, style = MaterialTheme.typography.labelMedium, color = MaterialTheme.colorScheme.primary)
                        if (state.streamingText.isEmpty()) {
                            Row(verticalAlignment = Alignment.CenterVertically, horizontalArrangement = Arrangement.spacedBy(10.dp)) {
                                CircularProgressIndicator(Modifier.size(16.dp), strokeWidth = 2.dp)
                                Muted("Waiting for your provider…", Modifier.semantics { liveRegion = LiveRegionMode.Polite })
                            }
                        } else SelectionContainer { Text(state.streamingText, style = MaterialTheme.typography.bodyLarge) }
                        Text("Responding", style = MaterialTheme.typography.labelSmall, color = MaterialTheme.colorScheme.onSurfaceVariant)
                    }
                }
                items(state.messages.filter { !(state.sending && it.status == "streaming") }.asReversed(), key = { it.id }) {
                    MessageItem(it, companion)
                }
                if (state.messages.size >= 50) item(key = "load-earlier") {
                    TextButton(onClick = vm::olderMessages, enabled = !state.busy && !state.sending) { Text("Load earlier messages") }
                }
            }
        }
        if (!readyToChat && state.messages.isEmpty() && !state.sending) {
            Button(onClick = onSettings, colors = WingActionColors(),
                modifier = Modifier.padding(start = 24.dp, end = 24.dp, bottom = 4.dp).heightIn(min = 48.dp)) {
                Text(if (state.connected) "Open AI settings" else "Connect a provider")
            }
        }
        Surface(
            modifier = Modifier.fillMaxWidth().padding(horizontal = 12.dp, vertical = 8.dp),
            shape = MaterialTheme.shapes.large,
            color = MaterialTheme.colorScheme.surfaceContainer,
            border = BorderStroke(1.dp, MaterialTheme.colorScheme.outlineVariant)
        ) {
        Row(Modifier.padding(8.dp), verticalAlignment = Alignment.Bottom,
            horizontalArrangement = Arrangement.spacedBy(8.dp)) {
            TextField(draft, { vm.draft(it.take(32_000)) }, Modifier.weight(1f),
                label = { Text("Message " + companion, maxLines = 1) }, maxLines = 5,
                keyboardOptions = KeyboardOptions(imeAction = ImeAction.Send),
                keyboardActions = KeyboardActions(onSend = { if (canSend) vm.send() }),
                shape = MaterialTheme.shapes.medium,
                colors = TextFieldDefaults.colors(
                    focusedContainerColor = MaterialTheme.colorScheme.surfaceContainerLow,
                    unfocusedContainerColor = MaterialTheme.colorScheme.surfaceContainer,
                    unfocusedIndicatorColor = MaterialTheme.colorScheme.outlineVariant
                ))
            FilledIconButton(onClick = { if (state.sending) vm.cancelSend() else vm.send() },
                enabled = state.sending || canSend,
                modifier = Modifier.size(52.dp)) {
                Icon(if (state.sending) Icons.Default.Close else Icons.AutoMirrored.Filled.Send,
                    if (state.sending) "Stop response" else "Send message")
            }
        }
        }
    }
    if (historyOpen) ModalBottomSheet(onDismissRequest = { historyOpen = false }) {
        LazyColumn(contentPadding = PaddingValues(24.dp), verticalArrangement = Arrangement.spacedBy(12.dp)) {
            item { Text("Your conversations", style = MaterialTheme.typography.headlineMedium) }
            if (state.snapshot?.conversations.isNullOrEmpty()) item { Muted("No conversations yet.") }
            items(state.snapshot?.conversations.orEmpty(), key = { it.id }) { conversation ->
                TextButton(onClick = { vm.openConversation(conversation.id); historyOpen = false }) {
                    Column(Modifier.fillMaxWidth()) {
                        Text(conversation.title, style = MaterialTheme.typography.titleMedium)
                        Muted(formatMoment(conversation.updatedAt))
                    }
                }
            }
        }
    }
}

@Composable private fun MessageItem(message: ChatMessage, companion: String) {
    val isUser = message.role == "user"
    Column(Modifier.fillMaxWidth(), horizontalAlignment = if (isUser) Alignment.End else Alignment.Start,
        verticalArrangement = Arrangement.spacedBy(7.dp)) {
        Text(if (isUser) "You" else companion, style = MaterialTheme.typography.labelMedium,
            color = MaterialTheme.colorScheme.primary)
        if (isUser) Surface(color = MaterialTheme.colorScheme.surfaceContainer, shape = MaterialTheme.shapes.large) {
            SelectionContainer { Text(message.content, Modifier.padding(16.dp), style = MaterialTheme.typography.bodyLarge) }
        } else SelectionContainer {
            Text(message.content.ifBlank { "No response was saved." }, style = MaterialTheme.typography.bodyLarge)
        }
        if (message.status != "complete") Text(
            when (message.status) { "interrupted" -> "Response interrupted"; "failed" -> "Response failed"; else -> "Response unfinished" },
            style = MaterialTheme.typography.labelMedium, color = MaterialTheme.colorScheme.error)
    }
}
