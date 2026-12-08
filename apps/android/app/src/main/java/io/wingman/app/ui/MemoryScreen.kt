package io.wingman.app.ui

import androidx.compose.foundation.layout.*
import androidx.compose.foundation.lazy.LazyColumn
import androidx.compose.foundation.lazy.items
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.verticalScroll
import androidx.compose.material3.*
import androidx.compose.runtime.*
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.unit.Dp
import androidx.compose.ui.unit.dp
import io.wingman.app.WingmanState
import io.wingman.app.WingmanViewModel
import io.wingman.app.core.Memory
import io.wingman.app.core.formatMoment
import java.time.Instant
import java.time.temporal.ChronoUnit

/** People-words for the engine's memory kinds. */
internal fun kindLabel(kind: String) = when (kind) {
    "working" -> "For now"; "episodic" -> "Moment"; "semantic" -> "Fact"
    "procedural" -> "How you like it"; "prospective" -> "Plan"; "knowledge" -> "Reference"
    else -> kind.replaceFirstChar { it.uppercase() }
}

internal fun sourceLabel(source: String) = when (source) {
    "user" -> "Added by you"; "conversation", "chat" -> "From a conversation"; "import" -> "Imported"
    else -> source.replace('_', ' ').replaceFirstChar { it.uppercase() }
}

@OptIn(ExperimentalLayoutApi::class)
@Composable fun MemoryScreen(state: WingmanState, vm: WingmanViewModel, snackbarClearance: Dp = 0.dp, onSettings: () -> Unit) {
    val p = Wingman.palette
    val name = state.snapshot?.companion?.name ?: "Wingman"
    var editorOpen by remember { mutableStateOf(false) }
    var editing by remember { mutableStateOf<Memory?>(null) }
    var deleting by remember { mutableStateOf<Memory?>(null) }
    LaunchedEffect(Unit) { vm.searchMemories(state.memoryQuery) }
    LaunchedEffect(state.memorySaveReceipt) { if (state.memorySaveReceipt > 0) editorOpen = false }
    Column(Modifier.fillMaxSize()) {
        TabHeader("Memory", onSettings)
        // A success notice must not cover the last memory's edit/delete touch area.
        LazyColumn(Modifier.fillMaxSize(), contentPadding = PaddingValues(
            start = Space.margin, top = Space.xs, end = Space.margin, bottom = Space.xl + snackbarClearance),
            verticalArrangement = Arrangement.spacedBy(Space.m)) {
            item { Muted("What $name remembers about you. Correct or remove anything, at any time.") }
            item {
                WingmanField(state.memoryQuery, vm::searchMemories, "Search memories", singleLine = true, leading = Glyphs.Search,
                    modifier = Modifier.padding(top = Space.s))
            }
            item { StoneAction("Add a memory", { editing = null; editorOpen = true }, enabled = !state.busy, glyph = Glyphs.Add) }
            item { Spacer(Modifier.height(Space.s)) }
            if (state.memories.isEmpty()) item {
                if (state.memoryQuery.isBlank()) EmptyState("Nothing kept yet.",
                    "Start with something small: a preference, a project, or how you like things done. A memory is only saved when you confirm it.")
                else EmptyState("No memories match “${state.memoryQuery}”.", "Try another word, or clear the search to see everything.")
            }
            items(state.memories, key = { it.id }) { memory ->
                Column(Modifier.fillMaxWidth()) {
                    Hairline()
                    Row(Modifier.fillMaxWidth().padding(top = Space.xs), verticalAlignment = Alignment.CenterVertically) {
                        Row(Modifier.weight(1f), verticalAlignment = Alignment.CenterVertically, horizontalArrangement = Arrangement.spacedBy(Space.s)) {
                            Text(kindLabel(memory.kind), style = MaterialTheme.typography.labelMedium, color = p.sageInk)
                            if (memory.pinned) {
                                Icon(Glyphs.Pin, null, Modifier.size(14.dp), tint = p.inkMuted)
                                Fine("Pinned")
                            }
                        }
                        GlyphButton(Glyphs.Edit, "Edit memory", { editing = memory; editorOpen = true }, enabled = !state.busy, tint = p.inkMuted)
                        GlyphButton(Glyphs.Delete, "Delete memory", { deleting = memory }, enabled = !state.busy, tint = p.inkMuted)
                    }
                    Text(memory.content, style = MaterialTheme.typography.bodyLarge, color = p.ink)
                    Fine(listOfNotNull(
                        if (memory.confirmed) "Confirmed" else "Needs your review",
                        sourceLabel(memory.source),
                        if (memory.sensitive) "Private: kept out of AI context" else null,
                        memory.expiresAt?.let { "Kept until " + formatMoment(it) }
                    ).joinToString(" · "), Modifier.padding(top = Space.xs, bottom = Space.s))
                }
            }
            if (state.moreMemories) item {
                QuietAction("Load more memories", vm::loadMoreMemories, enabled = !state.busy)
            }
        }
    }
    if (editorOpen) MemoryEditor(editing, state.busy, onDismiss = { editorOpen = false }) { text, kind, sensitive, pinned, expires ->
        vm.saveMemory(editing, text, kind, sensitive, pinned, expires)
    }
    deleting?.let { memory ->
        WingmanDialog("Delete this memory?", { deleting = null },
            confirm = { QuietAction("Delete memory", { vm.deleteMemory(memory); deleting = null }, color = p.danger) },
            dismiss = { QuietAction("Keep it", { deleting = null }) }) {
            Text("It will be removed from this phone and its search index. Exports you made earlier, and anything already sent to an AI provider, are separate copies.",
                style = MaterialTheme.typography.bodyMedium)
        }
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
    // Which retention choice is showing; "kept" preserves an existing custom expiry untouched.
    var retention by remember(existing?.id) { mutableStateOf(if (existing?.expiresAt == null) "forever" else "kept") }
    WingmanDialog(if (existing == null) "What should I remember?" else "Correct this memory", { if (!busy) onDismiss() },
        confirm = { QuietAction(if (busy) "Saving…" else "Save memory", { onSave(content, kind, sensitive, pinned, expires) },
            enabled = content.isNotBlank() && !busy) },
        dismiss = { QuietAction("Cancel", onDismiss, enabled = !busy, color = Wingman.palette.inkMuted) }) {
        Column(Modifier.verticalScroll(rememberScrollState()), verticalArrangement = Arrangement.spacedBy(Space.m)) {
            WingmanField(content, { content = it.take(16_000) }, "Memory", minLines = 3, maxLines = 7)
            SectionLabel("Kind")
            FlowRow(horizontalArrangement = Arrangement.spacedBy(6.dp), verticalArrangement = Arrangement.spacedBy(6.dp)) {
                Memory.kinds.forEach { value -> Choice(kindLabel(value), kind == value, { kind = value }) }
            }
            SettingToggle("Private", "Never include this saved memory when talking to an AI provider. Anything you type in chat is still sent.", sensitive) { sensitive = it }
            SettingToggle("Pin", "Keep it at hand in your memory list.", pinned) { pinned = it }
            SectionLabel("Keep it")
            FlowRow(horizontalArrangement = Arrangement.spacedBy(6.dp), verticalArrangement = Arrangement.spacedBy(6.dp)) {
                Choice("Until I delete it", retention == "forever", { retention = "forever"; expires = null })
                Choice("30 days", retention == "30", { retention = "30"; expires = Instant.now().plus(30, ChronoUnit.DAYS).epochSecond })
                Choice("90 days", retention == "90", { retention = "90"; expires = Instant.now().plus(90, ChronoUnit.DAYS).epochSecond })
            }
            expires?.let { Fine("Removed automatically after " + formatMoment(it)) }
            if (existing != null) Fine(sourceLabel(existing.source) + " · Version " + existing.version)
        }
    }
}
