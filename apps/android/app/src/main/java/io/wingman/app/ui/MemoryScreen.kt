package io.wingman.app.ui

import androidx.compose.foundation.layout.*
import androidx.compose.foundation.lazy.LazyColumn
import androidx.compose.foundation.lazy.items
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.verticalScroll
import androidx.compose.material.icons.Icons
import androidx.compose.material.icons.filled.Add
import androidx.compose.material.icons.filled.Delete
import androidx.compose.material.icons.filled.Edit
import androidx.compose.material.icons.filled.Search
import androidx.compose.material3.*
import androidx.compose.runtime.*
import androidx.compose.ui.Modifier
import androidx.compose.ui.unit.Dp
import androidx.compose.ui.unit.dp
import io.wingman.app.WingmanState
import io.wingman.app.WingmanViewModel
import io.wingman.app.core.Memory
import io.wingman.app.core.formatMoment
import java.time.Instant
import java.time.temporal.ChronoUnit

@Composable fun MemoryScreen(state: WingmanState, vm: WingmanViewModel, snackbarClearance: Dp = 0.dp) {
    var editorOpen by remember { mutableStateOf(false) }
    var editing by remember { mutableStateOf<Memory?>(null) }
    var deleting by remember { mutableStateOf<Memory?>(null) }
    LaunchedEffect(Unit) { vm.searchMemories(state.memoryQuery) }
    LaunchedEffect(state.memorySaveReceipt) { if (state.memorySaveReceipt > 0) editorOpen = false }
    // A success notice must not cover the last memory's edit/delete touch area.
    LazyColumn(Modifier.fillMaxSize(), contentPadding = PaddingValues(
        start = 24.dp, top = 24.dp, end = 24.dp, bottom = 24.dp + snackbarClearance),
        verticalArrangement = Arrangement.spacedBy(18.dp)) {
        item { PageHeading("Your memory", "Search what you’ve saved or add something you want to keep.") }
        item { Muted("You decide what belongs here. Inspect, correct, or remove a memory at any time.") }
        item {
            OutlinedTextField(state.memoryQuery, vm::searchMemories, Modifier.fillMaxWidth(), singleLine = true,
                label = { Text("Search memories") }, leadingIcon = { Icon(Icons.Default.Search, null) })
        }
        item { FilledTonalButton(onClick = { editing = null; editorOpen = true }, enabled = !state.busy) {
            Icon(Icons.Default.Add, null); Spacer(Modifier.width(8.dp)); Text("Add a memory")
        } }
        if (state.memories.isEmpty()) item { Panel {
            Text(if (state.memoryQuery.isBlank()) "Start with something small." else "No matching memories.", style = MaterialTheme.typography.titleMedium)
            Muted(if (state.memoryQuery.isBlank()) "A preference, a project, or how you like things done. Memories you add are confirmed by you."
                else "Try a different word, or clear the search to see your saved memories.")
        } }
        items(state.memories, key = { it.id }) { memory ->
            Panel {
                Row(Modifier.fillMaxWidth(), horizontalArrangement = Arrangement.SpaceBetween) {
                    Text(memory.kind.replaceFirstChar { it.uppercase() }, style = MaterialTheme.typography.labelMedium,
                        color = MaterialTheme.colorScheme.primary)
                    if (memory.pinned) Text("Pinned", style = MaterialTheme.typography.labelSmall)
                }
                Text(memory.content, style = MaterialTheme.typography.bodyLarge)
                Muted((if (memory.confirmed) "Confirmed" else "Needs review") +
                    " · " + memory.source + if (memory.sensitive) " · Sensitive" else "")
                memory.expiresAt?.let { Muted("Retained until " + formatMoment(it)) }
                Row(Modifier.fillMaxWidth(), horizontalArrangement = Arrangement.End) {
                    IconButton(onClick = { editing = memory; editorOpen = true }, enabled = !state.busy) { Icon(Icons.Default.Edit, "Edit memory") }
                    IconButton(onClick = { deleting = memory }, enabled = !state.busy) { Icon(Icons.Default.Delete, "Delete memory") }
                }
            }
        }
        if (state.moreMemories) item { TextButton(onClick = vm::loadMoreMemories, enabled = !state.busy) { Text("Load more memories") } }
    }
    if (editorOpen) MemoryEditor(editing, state.busy, onDismiss = { editorOpen = false }) { text, kind, sensitive, pinned, expires ->
        vm.saveMemory(editing, text, kind, sensitive, pinned, expires)
    }
    deleting?.let { memory ->
        AlertDialog(onDismissRequest = { deleting = null }, title = { Text("Delete this memory?") },
            text = { Text("Its searchable records will be removed from this device. Existing exports and past provider submissions are separate copies.") },
            confirmButton = { TextButton(onClick = { vm.deleteMemory(memory); deleting = null }) { Text("Delete memory") } },
            dismissButton = { TextButton(onClick = { deleting = null }) { Text("Keep it") } })
    }
}

@OptIn(ExperimentalLayoutApi::class)
@Composable private fun MemoryEditor(
    existing: Memory?, busy: Boolean, onDismiss: () -> Unit,
    onSave: (String, String, Boolean, Boolean, Long?) -> Unit
) {
    var content by remember(existing?.id) { mutableStateOf(existing?.content.orEmpty()) }
    var kind by remember(existing?.id) { mutableStateOf(existing?.kind ?: "semantic") }
    var sensitive by remember(existing?.id) { mutableStateOf(existing?.sensitive ?: false) }
    var pinned by remember(existing?.id) { mutableStateOf(existing?.pinned ?: false) }
    var expires by remember(existing?.id) { mutableStateOf(existing?.expiresAt) }
    AlertDialog(onDismissRequest = { if (!busy) onDismiss() }, title = { Text(if (existing == null) "What should I remember?" else "Correct this memory") },
        text = {
            Column(Modifier.verticalScroll(rememberScrollState()), verticalArrangement = Arrangement.spacedBy(12.dp)) {
                OutlinedTextField(content, { content = it.take(16_000) }, label = { Text("Memory") },
                    modifier = Modifier.fillMaxWidth(), minLines = 3, maxLines = 7)
                Text("Category", style = MaterialTheme.typography.labelLarge)
                FlowRow(horizontalArrangement = Arrangement.spacedBy(6.dp)) {
                    Memory.kinds.forEach { value ->
                        FilterChip(selected = kind == value, onClick = { kind = value },
                            label = { Text(value.replaceFirstChar { it.uppercase() }) })
                    }
                }
                SettingToggle("Sensitive", "This saved record is excluded from AI context retrieval. The same information typed in chat can still be sent to your selected provider.", sensitive) { sensitive = it }
                SettingToggle("Pin memory", "Keep this memory easy to find.", pinned) { pinned = it }
                Text("Retention", style = MaterialTheme.typography.labelLarge)
                FlowRow(horizontalArrangement = Arrangement.spacedBy(6.dp)) {
                    FilterChip(selected = expires == null, onClick = { expires = null }, label = { Text("Until I delete it") })
                    FilterChip(selected = false, onClick = { expires = Instant.now().plus(30, ChronoUnit.DAYS).epochSecond }, label = { Text("30 days") })
                    FilterChip(selected = false, onClick = { expires = Instant.now().plus(90, ChronoUnit.DAYS).epochSecond }, label = { Text("90 days") })
                }
                expires?.let { Muted("Expires " + formatMoment(it)) }
                if (existing != null) Muted("Source: " + existing.source + " · Version " + existing.version)
            }
        },
        confirmButton = { TextButton(onClick = { onSave(content, kind, sensitive, pinned, expires) }, enabled = content.isNotBlank() && !busy) { Text(if (busy) "Saving…" else "Save memory") } },
        dismissButton = { TextButton(onClick = onDismiss, enabled = !busy) { Text("Cancel") } })
}
