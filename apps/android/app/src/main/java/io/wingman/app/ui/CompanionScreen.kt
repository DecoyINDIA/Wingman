package io.wingman.app.ui

import androidx.compose.animation.animateContentSize
import androidx.compose.foundation.BorderStroke
import androidx.compose.foundation.background
import androidx.compose.foundation.clickable
import androidx.compose.foundation.verticalScroll
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.layout.*
import androidx.compose.foundation.lazy.LazyColumn
import androidx.compose.foundation.lazy.items
import androidx.compose.foundation.lazy.rememberLazyListState
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.foundation.text.KeyboardActions
import androidx.compose.foundation.text.KeyboardOptions
import androidx.compose.foundation.text.selection.SelectionContainer
import androidx.compose.material3.*
import androidx.compose.runtime.*
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.semantics.LiveRegionMode
import androidx.compose.ui.semantics.Role
import androidx.compose.ui.semantics.contentDescription
import androidx.compose.ui.semantics.heading
import androidx.compose.ui.semantics.liveRegion
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.text.input.ImeAction
import androidx.compose.ui.text.input.KeyboardCapitalization
import androidx.compose.ui.text.style.TextOverflow
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp
import androidx.lifecycle.compose.collectAsStateWithLifecycle
import io.wingman.app.WingmanState
import io.wingman.app.WingmanViewModel
import io.wingman.app.core.ChatMessage
import io.wingman.app.core.DailyBrief
import io.wingman.app.core.formatMoment
import java.time.LocalTime

/** Header used by every tab: a title, with Settings always in the same place. */
@Composable fun TabHeader(title: String, onSettings: () -> Unit, trailing: @Composable RowScope.() -> Unit = {}) {
    Row(Modifier.fillMaxWidth().padding(start = Space.margin, end = Space.xs, top = Space.m, bottom = Space.xs),
        verticalAlignment = Alignment.CenterVertically) {
        ScreenTitle(title, Modifier.weight(1f))
        trailing()
        GlyphButton(Glyphs.Settings, "Settings", onSettings)
    }
}

/** Short, readable model name: "meta-llama/llama-3.3-8b-instruct:free" → "llama-3.3-8b-instruct". */
internal fun modelLabel(id: String) = id.substringAfterLast('/').removeSuffix(":free")

@OptIn(ExperimentalMaterial3Api::class)
@Composable fun CompanionScreen(
    state: WingmanState, vm: WingmanViewModel, onSettings: () -> Unit, onReminders: () -> Unit, onMemory: () -> Unit
) {
    val p = Wingman.palette
    val companion = state.snapshot?.companion ?: return
    val draft by vm.composer.collectAsStateWithLifecycle()
    var historyOpen by remember { mutableStateOf(false) }
    val ready = state.connected && state.snapshot.settings.remoteAiEnabled
    val canSend = ready && draft.isNotBlank() && !state.busy && !state.sending
    val presence = when { state.sending -> Presence.Attending; ready -> Presence.Resting; else -> Presence.Away }
    val inConversation = state.messages.isNotEmpty() || state.sending

    Column(Modifier.fillMaxSize().imePadding()) {
        // Presence header: the companion, what it is doing, and the three things you can do with the thread.
        Row(Modifier.fillMaxWidth().padding(start = Space.margin, end = Space.xs, top = Space.m, bottom = Space.s),
            verticalAlignment = Alignment.CenterVertically, horizontalArrangement = Arrangement.spacedBy(Space.m)) {
            PairMark(Modifier.size(40.dp), presence)
            Column(Modifier.weight(1f).semantics(mergeDescendants = true) { liveRegion = LiveRegionMode.Polite }) {
                Text(companion.name, style = MaterialTheme.typography.titleLarge, color = p.ink, maxLines = 1,
                    overflow = TextOverflow.Ellipsis, modifier = Modifier.semantics { heading() })
                Fine(when {
                    state.sending -> "Writing a reply…"
                    ready -> "Ready · " + modelLabel(state.connectionModel)
                    state.connected -> "Cloud AI is off"
                    else -> "On this phone only"
                }, color = if (state.sending) p.sageInk else p.inkMuted)
            }
            GlyphButton(Glyphs.History, "Conversation history", { historyOpen = true }, enabled = !state.sending)
            if (inConversation) GlyphButton(Glyphs.Add, "New conversation", vm::newConversation, enabled = !state.busy && !state.sending)
            GlyphButton(Glyphs.Settings, "Settings", onSettings)
        }
        if (inConversation) Transcript(state, vm, companion.name, Modifier.weight(1f))
        else Today(state, ready, onSettings, onReminders, onMemory, { vm.openConversation(it) }, vm::acknowledgeBrief, Modifier.weight(1f))
        Composer(draft, vm::draft, companion.name, ready, state.connected, state.sending, canSend,
            send = vm::send, stop = vm::cancelSend)
    }
    if (historyOpen) ModalBottomSheet(onDismissRequest = { historyOpen = false }, containerColor = p.raised,
        dragHandle = { BottomSheetDefaults.DragHandle(color = p.line) }) {
        LazyColumn(contentPadding = PaddingValues(start = Space.margin, end = Space.margin, bottom = Space.xl),
            verticalArrangement = Arrangement.spacedBy(Space.xs)) {
            item { Text("Conversations", Modifier.padding(bottom = Space.s).semantics { heading() },
                style = MaterialTheme.typography.headlineMedium, color = p.ink) }
            if (state.snapshot.conversations.isEmpty()) item { Muted("No conversations yet.") }
            items(state.snapshot.conversations, key = { it.id }) { conversation ->
                val current = conversation.id == state.conversationId
                Row(Modifier.fillMaxWidth().heightIn(min = 60.dp)
                    .background(if (current) p.stone else p.raised, MaterialTheme.shapes.small)
                    .clickable(role = Role.Button) { vm.openConversation(conversation.id); historyOpen = false }
                    .padding(horizontal = Space.m, vertical = Space.s), verticalAlignment = Alignment.CenterVertically) {
                    Column(Modifier.weight(1f)) {
                        Text(conversation.title, style = MaterialTheme.typography.titleMedium, color = p.ink,
                            maxLines = 1, overflow = TextOverflow.Ellipsis)
                        Fine(formatMoment(conversation.updatedAt))
                    }
                    if (current) Fine("Open", color = p.sageInk)
                }
            }
        }
    }
}

/** The quiet room before a conversation: greeting, what needs you, and what is coming. */
@Composable private fun Today(
    state: WingmanState, ready: Boolean, onSettings: () -> Unit, onReminders: () -> Unit, onMemory: () -> Unit,
    onConversation: (String) -> Unit, onAcknowledgeBrief: (String) -> Unit, modifier: Modifier
) {
    val p = Wingman.palette
    val snapshot = state.snapshot ?: return
    val greeting = when (LocalTime.now().hour) { in 5..11 -> "Good morning."; in 12..16 -> "Good afternoon."; in 17..21 -> "Good evening."; else -> "Still up?" }
    val upcoming = state.tasks.filter { it.action != "brief" && it.state in listOf("scheduled", "pending", "retrying", "running") }
        .sortedBy { it.nextRunAt ?: Long.MAX_VALUE }.take(3)
    val last = snapshot.conversations.firstOrNull()
    // Anchored to the composer: the greeting is the companion's opening line, so it sits
    // where the conversation will continue. Context (what's coming, what's kept) stacks above it.
    // A plain scrolling column (a handful of rows) that opens at its end, so the greeting and its
    // one action stay in view above the composer even on a short screen; context scrolls up.
    BoxWithConstraints(modifier.fillMaxWidth()) {
    val viewport = maxHeight
    Column(Modifier.fillMaxWidth().verticalScroll(rememberScrollState(), reverseScrolling = true).heightIn(min = viewport)
        .padding(start = Space.margin, end = Space.margin, top = Space.l, bottom = Space.xl),
        verticalArrangement = Arrangement.spacedBy(Space.m, Alignment.Bottom)) {
        run {
            val memories = snapshot.memoryCount
            val reminders = state.activeReminderCount
            FlowRow(Modifier.fillMaxWidth(), itemVerticalAlignment = Alignment.CenterVertically,
                horizontalArrangement = Arrangement.spacedBy(Space.xs)) {
                Icon(Glyphs.Lock, null, Modifier.size(16.dp), tint = p.inkMuted)
                Fine("Kept on this phone:")
                Text(plural(memories, "memory", "memories"), Modifier.heightIn(min = Space.touch).clickable(role = Role.Button, onClick = onMemory)
                    .wrapContentHeight().padding(horizontal = Space.xs), style = MaterialTheme.typography.labelMedium, color = p.ink)
                Fine("·")
                Text(plural(reminders, "reminder", "reminders"), Modifier.heightIn(min = Space.touch).clickable(role = Role.Button, onClick = onReminders)
                    .wrapContentHeight().padding(horizontal = Space.xs), style = MaterialTheme.typography.labelMedium, color = p.ink)
            }
        }
        if (upcoming.isNotEmpty()) {
            run { SectionLabel("Coming up", Modifier.padding(top = Space.m)) { QuietAction("All reminders", onReminders) } }
            upcoming.forEach { task ->
                Row(Modifier.fillMaxWidth().clickable(role = Role.Button, onClick = onReminders).padding(vertical = Space.xs),
                    verticalAlignment = Alignment.Top, horizontalArrangement = Arrangement.spacedBy(Space.l)) {
                    TimeStamp(task.nextRunAt, task.timezone, Modifier.width(timeColumn()))
                    Text(task.title, Modifier.weight(1f), style = MaterialTheme.typography.bodyLarge, color = p.ink)
                }
            }
        }
        last?.let { conversation ->
            run { SectionLabel("Pick up where you left off", Modifier.padding(top = Space.m)) }
            run {
                Row(Modifier.fillMaxWidth().background(p.stone, MaterialTheme.shapes.small)
                    .clickable(role = Role.Button) { onConversation(conversation.id) }
                    .padding(horizontal = Space.l, vertical = Space.m), verticalAlignment = Alignment.CenterVertically) {
                    Column(Modifier.weight(1f)) {
                        Text(conversation.title, style = MaterialTheme.typography.titleMedium, color = p.ink, maxLines = 2, overflow = TextOverflow.Ellipsis)
                        Fine(formatMoment(conversation.updatedAt))
                    }
                    Icon(Glyphs.Forward, null, Modifier.size(20.dp), tint = p.inkMuted)
                }
            }
        }
        state.activeBrief?.let { brief ->
            DailyBriefCard(
                brief = brief,
                timezone = snapshot.settings.timezone,
                busy = state.busy,
                onAcknowledge = onAcknowledgeBrief,
                modifier = Modifier.padding(top = Space.m)
            )
        }
        run {
            Column(Modifier.padding(top = Space.section), verticalArrangement = Arrangement.spacedBy(Space.s)) {
                Text(greeting, Modifier.semantics { heading() }, style = CompanionVoice.copy(fontSize = 30.sp, lineHeight = 38.sp), color = p.ink)
                Text(when {
                    ready -> "What’s on your mind?"
                    state.connected -> "Cloud AI is off, so I can’t reply right now. Memory and reminders still work here."
                    else -> "I can already keep memories and reminders on this phone. To talk, connect an AI provider."
                }, style = CompanionVoice, color = p.inkMuted)
            }
        }
        if (!ready) run {
            PrimaryAction(if (state.connected) "Turn on Cloud AI" else "Connect a provider", onSettings, Modifier.padding(top = Space.s))
        }
    }
    }
}

internal fun plural(count: Long, one: String, many: String) = "$count " + if (count == 1L) one else many
internal fun plural(count: Int, one: String, many: String) = plural(count.toLong(), one, many)

@Composable internal fun DailyBriefCard(
    brief: DailyBrief,
    timezone: String,
    busy: Boolean,
    onAcknowledge: (String) -> Unit,
    modifier: Modifier = Modifier
) {
    val p = Wingman.palette
    Surface(
        modifier = modifier.fillMaxWidth(),
        color = p.sageWash,
        shape = MaterialTheme.shapes.medium,
        border = BorderStroke(1.dp, p.line)
    ) {
        Column(
            modifier = Modifier.padding(Space.l),
            verticalArrangement = Arrangement.spacedBy(Space.s)
        ) {
            Row(
                modifier = Modifier.fillMaxWidth(),
                verticalAlignment = Alignment.CenterVertically,
                horizontalArrangement = Arrangement.spacedBy(Space.s)
            ) {
                StatusDot(p.sage)
                Text(
                    brief.title,
                    modifier = Modifier.weight(1f).semantics { heading() },
                    style = MaterialTheme.typography.titleMedium,
                    color = p.ink
                )
                Fine(formatMoment(brief.completedAt, timezone), color = p.inkMuted)
            }
            Text(
                brief.body,
                style = MaterialTheme.typography.bodyMedium,
                color = p.ink
            )
            Row(
                modifier = Modifier.fillMaxWidth(),
                verticalAlignment = Alignment.CenterVertically,
                horizontalArrangement = Arrangement.spacedBy(Space.s)
            ) {
                Fine(
                    "Composed on this phone · no network",
                    modifier = Modifier.weight(1f),
                    color = p.inkMuted
                )
                StoneAction(
                    text = "Dismiss brief",
                    onClick = { onAcknowledge(brief.runId) },
                    enabled = !busy
                )
            }
        }
    }
}

@Composable private fun Transcript(state: WingmanState, vm: WingmanViewModel, companion: String, modifier: Modifier) {
    val p = Wingman.palette
    val listState = rememberLazyListState()
    LaunchedEffect(state.conversationId, state.messages.lastOrNull()?.id) { if (state.messages.isNotEmpty()) listState.scrollToItem(0) }
    LazyColumn(modifier.fillMaxWidth(), state = listState, reverseLayout = true,
        contentPadding = PaddingValues(horizontal = Space.margin, vertical = Space.l), verticalArrangement = Arrangement.spacedBy(Space.xl)) {
        if (state.sending) item(key = "live") {
            Column(Modifier.fillMaxWidth().animateContentSize(), verticalArrangement = Arrangement.spacedBy(Space.s)) {
                if (state.streamingText.isEmpty()) {
                    Row(verticalAlignment = Alignment.CenterVertically, horizontalArrangement = Arrangement.spacedBy(Space.s)) {
                        PairMark(Modifier.size(22.dp), Presence.Attending)
                        Fine("Waiting for your provider…", Modifier.semantics { liveRegion = LiveRegionMode.Polite })
                    }
                } else SelectionContainer {
                    Text(state.streamingText, style = CompanionVoice, color = p.ink)
                }
            }
        }
        items(state.messages.filter { !(state.sending && it.status == "streaming") }.asReversed(), key = { it.id }) {
            Message(it, companion)
        }
        if (state.messages.size >= 50) item(key = "earlier") {
            Box(Modifier.fillMaxWidth(), contentAlignment = Alignment.Center) {
                QuietAction("Load earlier messages", vm::olderMessages, enabled = !state.busy && !state.sending, color = p.inkMuted)
            }
        }
    }
}

@Composable private fun Message(message: ChatMessage, companion: String) {
    val p = Wingman.palette
    val mine = message.role == "user"
    Column(Modifier.fillMaxWidth(), horizontalAlignment = if (mine) Alignment.End else Alignment.Start,
        verticalArrangement = Arrangement.spacedBy(Space.xs)) {
        if (mine) {
            SelectionContainer(Modifier.fillMaxWidth(.86f).wrapContentWidth(Alignment.End)) {
                Text(message.content, Modifier
                    .background(p.stone, RoundedCornerShape(18.dp, 18.dp, 6.dp, 18.dp))
                    .padding(horizontal = Space.l, vertical = Space.m), style = MaterialTheme.typography.bodyLarge, color = p.ink)
            }
        } else {
            // The companion speaks in its own typeface, unboxed, at reading width.
            SelectionContainer {
                Text(message.content.ifBlank { "No response was saved." }, style = CompanionVoice, color = p.ink)
            }
        }
        if (message.status != "complete") Row(verticalAlignment = Alignment.CenterVertically, horizontalArrangement = Arrangement.spacedBy(6.dp)) {
            StatusDot(p.danger, size = 6.dp)
            Fine(when (message.status) { "interrupted" -> "Response interrupted"; "failed" -> "Response failed"; else -> "Response unfinished" }, color = p.danger)
        }
    }
}

@Composable private fun Composer(
    draft: String, onDraft: (String) -> Unit, companion: String, ready: Boolean, connected: Boolean,
    sending: Boolean, canSend: Boolean, send: () -> Unit, stop: () -> Unit
) {
    val p = Wingman.palette
    Row(Modifier.fillMaxWidth().background(p.canvas).padding(start = Space.m, end = Space.m, top = Space.xs, bottom = Space.m),
        verticalAlignment = Alignment.Bottom, horizontalArrangement = Arrangement.spacedBy(Space.s)) {
        TextField(draft, { onDraft(it.take(32_000)) }, Modifier.weight(1f).heightIn(min = 52.dp), enabled = ready || sending || draft.isNotEmpty(),
            placeholder = { Text(when { ready -> "Message $companion"; connected -> "Turn on Cloud AI to talk"; else -> "Connect a provider to talk" }, maxLines = 1) },
            maxLines = 6, textStyle = MaterialTheme.typography.bodyLarge,
            keyboardOptions = KeyboardOptions(capitalization = KeyboardCapitalization.Sentences, imeAction = ImeAction.Send),
            keyboardActions = KeyboardActions(onSend = { if (canSend) send() }),
            shape = RoundedCornerShape(18.dp), colors = fieldColors())
        val active = sending || canSend
        FilledIconButton(onClick = { if (sending) stop() else send() }, enabled = active, modifier = Modifier.size(52.dp),
            shape = RoundedCornerShape(16.dp),
            colors = IconButtonDefaults.filledIconButtonColors(containerColor = p.action, contentColor = p.onAction,
                disabledContainerColor = p.stone, disabledContentColor = p.inkFaint)) {
            Icon(if (sending) Glyphs.Stop else Glyphs.Send, if (sending) "Stop response" else "Send message", Modifier.size(22.dp))
        }
    }
}

/** Time first, date second: the shape people read reminders in. Tabular figures keep columns still. */
@Composable fun TimeStamp(seconds: Long?, zone: String, modifier: Modifier = Modifier) {
    val p = Wingman.palette
    Column(modifier) {
        if (seconds == null) { Fine("No time"); return@Column }
        val moment = java.time.Instant.ofEpochSecond(seconds).atZone(zoneOrDevice(zone))
        Text(java.time.format.DateTimeFormatter.ofPattern("h:mm a").format(moment),
            style = MaterialTheme.typography.titleMedium.copy(fontFeatureSettings = "tnum"), color = p.ink)
        Fine(dayLabel(moment.toLocalDate()))
    }
}

/** A stored zone that no longer parses must not take the whole list down. */
internal fun zoneOrDevice(zone: String): java.time.ZoneId =
    runCatching { java.time.ZoneId.of(zone) }.getOrDefault(java.time.ZoneId.systemDefault())

/** Time column that grows with the user's font scale, so "10:30 AM" never wraps. */
@Composable internal fun timeColumn(base: Int = 76) = (base * maxOf(1f, androidx.compose.ui.platform.LocalDensity.current.fontScale)).dp

internal fun dayLabel(date: java.time.LocalDate): String {
    val today = java.time.LocalDate.now()
    return when (date) {
        today -> "Today"; today.plusDays(1) -> "Tomorrow"; today.minusDays(1) -> "Yesterday"
        else -> java.time.format.DateTimeFormatter.ofPattern(if (date.year == today.year) "EEE d MMM" else "d MMM yyyy").format(date)
    }
}

