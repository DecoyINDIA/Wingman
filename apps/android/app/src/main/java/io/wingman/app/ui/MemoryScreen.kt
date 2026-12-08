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
import io.wingman.app.R
import io.wingman.app.WingmanState
import io.wingman.app.WingmanViewModel
import io.wingman.app.core.Memory
import io.wingman.app.core.formatMoment
import java.time.Instant
import java.time.temporal.ChronoUnit

/** People-words for the engine's memory kinds. */
@Composable internal fun kindLabel(kind: String) = when (kind) {
    "working" -> wingmanString(R.string.memory_kind_working)
    "episodic" -> wingmanString(R.string.memory_kind_episodic)
    "semantic" -> wingmanString(R.string.memory_kind_semantic)
    "procedural" -> wingmanString(R.string.memory_kind_procedural)
    "prospective" -> wingmanString(R.string.memory_kind_prospective)
    "knowledge" -> wingmanString(R.string.memory_kind_knowledge)
    else -> kind.replaceFirstChar { it.uppercase() }
}

@Composable internal fun sourceLabel(source: String) = when (source) {
    "user" -> wingmanString(R.string.memory_source_user)
    "conversation", "chat" -> wingmanString(R.string.memory_source_chat)
    "import" -> wingmanString(R.string.memory_source_import)
    else -> source.replace('_', ' ').replaceFirstChar { it.uppercase() }
}

@OptIn(ExperimentalLayoutApi::class)
@Composable fun MemoryScreen(state: WingmanState, vm: WingmanViewModel, snackbarClearance: Dp = 0.dp, onSettings: () -> Unit) {
    val p = Wingman.palette
    val name = state.snapshot?.companion?.name ?: wingmanString(R.string.app_name)
    var editorOpen by remember { mutableStateOf(false) }
    var editing by remember { mutableStateOf<Memory?>(null) }
    var deleting by remember { mutableStateOf<Memory?>(null) }
    LaunchedEffect(Unit) { vm.searchMemories(state.memoryQuery) }
    LaunchedEffect(state.memorySaveReceipt) { if (state.memorySaveReceipt > 0) editorOpen = false }
    Column(Modifier.fillMaxSize()) {
        TabHeader(wingmanString(R.string.nav_memory), onSettings)
        // A success notice must not cover the last memory's edit/delete touch area.
        LazyColumn(
            Modifier.fillMaxSize(),
            contentPadding = PaddingValues(
                start = Space.margin, top = Space.xs, end = Space.margin, bottom = Space.xl + snackbarClearance
            ),
            verticalArrangement = Arrangement.spacedBy(Space.m)
        ) {
            item { Muted(wingmanString(R.string.memory_subtitle, name)) }
            item {
                WingmanField(
                    state.memoryQuery,
                    vm::searchMemories,
                    wingmanString(R.string.memory_search_label),
                    singleLine = true,
                    leading = Glyphs.Search,
                    modifier = Modifier.padding(top = Space.s)
                )
            }
            item {
                StoneAction(
                    wingmanString(R.string.memory_add),
                    { editing = null; editorOpen = true },
                    enabled = !state.busy,
                    glyph = Glyphs.Add
                )
            }
            item { Spacer(Modifier.height(Space.s)) }
            if (state.memories.isEmpty()) item {
                if (state.memoryQuery.isBlank()) {
                    EmptyState(wingmanString(R.string.memory_empty_title), wingmanString(R.string.memory_empty_detail))
                } else {
                    EmptyState(
                        wingmanString(R.string.memory_search_empty_title, state.memoryQuery),
                        wingmanString(R.string.memory_search_empty_detail)
                    )
                }
            }
            items(state.memories, key = { it.id }) { memory ->
                Column(Modifier.fillMaxWidth()) {
                    Hairline()
                    Row(Modifier.fillMaxWidth().padding(top = Space.xs), verticalAlignment = Alignment.CenterVertically) {
                        Row(Modifier.weight(1f), verticalAlignment = Alignment.CenterVertically, horizontalArrangement = Arrangement.spacedBy(Space.s)) {
                            Text(kindLabel(memory.kind), style = MaterialTheme.typography.labelMedium, color = p.sageInk)
                            if (memory.pinned) {
                                Icon(Glyphs.Pin, null, Modifier.size(14.dp), tint = p.inkMuted)
                                Fine(wingmanString(R.string.memory_pinned))
                            }
                        }
                        GlyphButton(Glyphs.Edit, wingmanString(R.string.memory_edit_cd), { editing = memory; editorOpen = true }, enabled = !state.busy, tint = p.inkMuted)
                        GlyphButton(Glyphs.Delete, wingmanString(R.string.memory_delete_cd), { deleting = memory }, enabled = !state.busy, tint = p.inkMuted)
                    }
                    Text(memory.content, style = MaterialTheme.typography.bodyLarge, color = p.ink)
                    Fine(
                        listOfNotNull(
                            if (memory.confirmed) wingmanString(R.string.memory_confirmed) else wingmanString(R.string.memory_needs_review),
                            sourceLabel(memory.source),
                            if (memory.sensitive) wingmanString(R.string.memory_private_badge) else null,
                            memory.expiresAt?.let { wingmanString(R.string.memory_kept_until, formatMoment(it)) }
                        ).joinToString(" · "),
                        Modifier.padding(top = Space.xs, bottom = Space.s)
                    )
                }
            }
            if (state.moreMemories) item {
                QuietAction(wingmanString(R.string.memory_load_more), vm::loadMoreMemories, enabled = !state.busy)
            }
        }
    }
    if (editorOpen) {
        MemoryEditor(editing, state.busy, onDismiss = { editorOpen = false }) { text, kind, sensitive, pinned, expires ->
            vm.saveMemory(editing, text, kind, sensitive, pinned, expires)
        }
    }
    deleting?.let { memory ->
        WingmanDialog(
            wingmanString(R.string.memory_delete_title),
            { deleting = null },
            confirm = { QuietAction(wingmanString(R.string.memory_delete_confirm), { vm.deleteMemory(memory); deleting = null }, color = p.danger) },
            dismiss = { QuietAction(wingmanString(R.string.memory_delete_keep), { deleting = null }) }
        ) {
            Text(wingmanString(R.string.memory_delete_body), style = MaterialTheme.typography.bodyMedium)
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
    WingmanDialog(
        if (existing == null) wingmanString(R.string.memory_editor_new_title) else wingmanString(R.string.memory_editor_edit_title),
        { if (!busy) onDismiss() },
        confirm = {
            QuietAction(
                if (busy) wingmanString(R.string.action_saving) else wingmanString(R.string.memory_editor_save),
                { onSave(content, kind, sensitive, pinned, expires) },
                enabled = content.isNotBlank() && !busy
            )
        },
        dismiss = { QuietAction(wingmanString(R.string.action_cancel), onDismiss, enabled = !busy, color = Wingman.palette.inkMuted) }
    ) {
        Column(Modifier.verticalScroll(rememberScrollState()), verticalArrangement = Arrangement.spacedBy(Space.m)) {
            WingmanField(content, { content = it.take(16_000) }, wingmanString(R.string.memory_editor_field), minLines = 3, maxLines = 7)
            SectionLabel(wingmanString(R.string.memory_editor_kind))
            FlowRow(horizontalArrangement = Arrangement.spacedBy(6.dp), verticalArrangement = Arrangement.spacedBy(6.dp)) {
                Memory.kinds.forEach { value -> Choice(kindLabel(value), kind == value, { kind = value }) }
            }
            SettingToggle(wingmanString(R.string.memory_editor_private_title), wingmanString(R.string.memory_editor_private_detail), sensitive) { sensitive = it }
            SettingToggle(wingmanString(R.string.memory_editor_pin_title), wingmanString(R.string.memory_editor_pin_detail), pinned) { pinned = it }
            SectionLabel(wingmanString(R.string.memory_editor_keep_it))
            FlowRow(horizontalArrangement = Arrangement.spacedBy(6.dp), verticalArrangement = Arrangement.spacedBy(6.dp)) {
                Choice(wingmanString(R.string.memory_keep_forever), retention == "forever", { retention = "forever"; expires = null })
                Choice(wingmanString(R.string.memory_keep_30), retention == "30", { retention = "30"; expires = Instant.now().plus(30, ChronoUnit.DAYS).epochSecond })
                Choice(wingmanString(R.string.memory_keep_90), retention == "90", { retention = "90"; expires = Instant.now().plus(90, ChronoUnit.DAYS).epochSecond })
            }
            expires?.let { Fine(wingmanString(R.string.memory_expires_after, formatMoment(it))) }
            if (existing != null) Fine(wingmanString(R.string.memory_version_label, sourceLabel(existing.source), existing.version))
        }
    }
}
