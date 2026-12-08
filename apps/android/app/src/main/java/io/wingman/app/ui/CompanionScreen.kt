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
import androidx.compose.ui.semantics.heading
import androidx.compose.ui.semantics.liveRegion
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.text.input.ImeAction
import androidx.compose.ui.text.input.KeyboardCapitalization
import androidx.compose.ui.text.style.TextOverflow
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp
import androidx.lifecycle.compose.collectAsStateWithLifecycle
import io.wingman.app.R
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
        GlyphButton(Glyphs.Settings, wingmanString(R.string.action_settings), onSettings)
    }
}

/** Short, readable model name: "meta-llama/llama-3.3-8b-instruct:free" → "llama-3.3-8b-instruct". */
internal fun modelLabel(id: String) = id.substringAfterLast('/').removeSuffix(":free")

@OptIn(ExperimentalMaterial3Api::class)
@Composable fun CompanionScreen(
    state: WingmanState,
    vm: WingmanViewModel,
    onSettings: () -> Unit,
    onReminders: () -> Unit,
    onMemory: () -> Unit,
    onReminderHealth: () -> Unit = {}
) {
    val p = Wingman.palette
    val companion = state.snapshot?.companion ?: return
    val draft by vm.composer.collectAsStateWithLifecycle()
    var historyOpen by remember { mutableStateOf(false) }
    val ready = state.connected && state.snapshot.settings.remoteAiEnabled && !state.freeLimitReached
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
                    state.sending -> wingmanString(R.string.companion_status_writing)
                    state.freeLimitReached -> wingmanString(R.string.free_limit_title)
                    ready -> wingmanString(R.string.companion_status_ready, modelLabel(state.connectionModel))
                    state.connected -> wingmanString(R.string.companion_status_cloud_off)
                    else -> wingmanString(R.string.companion_status_phone_only)
                }, color = if (state.sending) p.sageInk else if (state.freeLimitReached) p.danger else p.inkMuted)
            }
            GlyphButton(Glyphs.History, wingmanString(R.string.companion_history_cd), { historyOpen = true }, enabled = !state.sending)
            if (inConversation) GlyphButton(Glyphs.Add, wingmanString(R.string.companion_new_conversation_cd), vm::newConversation, enabled = !state.busy && !state.sending)
            GlyphButton(Glyphs.Settings, wingmanString(R.string.action_settings), onSettings)
        }
        if (state.connectionLocked) {
            Panel(Modifier.padding(horizontal = Space.margin, vertical = Space.xs)) {
                Text(wingmanString(R.string.settings_keystore_locked_title), style = MaterialTheme.typography.titleMedium, color = p.ink)
                Fine(wingmanString(R.string.settings_keystore_locked_body), color = p.inkMuted)
                StoneAction(wingmanString(R.string.action_settings), onSettings, enabled = !state.busy)
            }
        }
        if (state.freeLimitReached) {
            FreeLimitReachedPanel(
                busy = state.busy,
                onSwitchRung0 = vm::switchToRung0,
                modifier = Modifier.padding(horizontal = Space.margin, vertical = Space.xs)
            )
        }
        if (inConversation) Transcript(state, vm, companion.name, Modifier.weight(1f))
        else Today(
            state = state,
            ready = ready,
            onSettings = onSettings,
            onReminders = onReminders,
            onMemory = onMemory,
            onReminderHealth = onReminderHealth,
            onConversation = { vm.openConversation(it) },
            onAcknowledgeBrief = vm::acknowledgeBrief,
            onAcceptTask = vm::acceptTask,
            onReopenTask = vm::reopenTask,
            modifier = Modifier.weight(1f)
        )
        Composer(draft, vm::draft, companion.name, ready, state.connected, state.sending, canSend,
            send = vm::send, stop = vm::cancelSend)
    }
    if (historyOpen) ModalBottomSheet(onDismissRequest = { historyOpen = false }, containerColor = p.raised,
        dragHandle = { BottomSheetDefaults.DragHandle(color = p.line) }) {
        LazyColumn(contentPadding = PaddingValues(start = Space.margin, end = Space.margin, bottom = Space.xl),
            verticalArrangement = Arrangement.spacedBy(Space.xs)) {
            item { Text(wingmanString(R.string.companion_conversations_title), Modifier.padding(bottom = Space.s).semantics { heading() },
                style = MaterialTheme.typography.headlineMedium, color = p.ink) }
            if (state.snapshot.conversations.isEmpty()) item { Muted(wingmanString(R.string.companion_no_conversations)) }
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
                    if (current) Fine(wingmanString(R.string.companion_conversation_open), color = p.sageInk)
                }
            }
        }
    }
}

/** The quiet room before a conversation: greeting, what needs you, and what is coming. */
@Composable private fun Today(
    state: WingmanState,
    ready: Boolean,
    onSettings: () -> Unit,
    onReminders: () -> Unit,
    onMemory: () -> Unit,
    onReminderHealth: () -> Unit,
    onConversation: (String) -> Unit,
    onAcknowledgeBrief: (String) -> Unit,
    onAcceptTask: (String) -> Unit,
    onReopenTask: (String, String) -> Unit,
    modifier: Modifier
) {
    val p = Wingman.palette
    val snapshot = state.snapshot ?: return
    val greeting = when (LocalTime.now().hour) {
        in 5..11 -> wingmanString(R.string.companion_greeting_morning)
        in 12..16 -> wingmanString(R.string.companion_greeting_afternoon)
        in 17..21 -> wingmanString(R.string.companion_greeting_evening)
        else -> wingmanString(R.string.companion_greeting_late)
    }
    val upcoming = state.tasks.filter { it.action != "brief" && it.state in listOf("scheduled", "pending", "retrying", "running") }
        .sortedBy { it.nextRunAt ?: Long.MAX_VALUE }.take(3)
    val last = snapshot.conversations.firstOrNull()
    // Anchored to the composer: the greeting is the companion's opening line, so it sits
    // where the conversation will continue. Context (what's coming, what's kept) stacks above it.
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
                    Fine(wingmanString(R.string.companion_kept_on_phone))
                    Text(
                        if (memories == 1) wingmanString(R.string.companion_memory_one, memories)
                        else wingmanString(R.string.companion_memory_many, memories),
                        Modifier.heightIn(min = Space.touch).clickable(role = Role.Button, onClick = onMemory)
                            .wrapContentHeight().padding(horizontal = Space.xs),
                        style = MaterialTheme.typography.labelMedium,
                        color = p.ink
                    )
                    Fine("·")
                    Text(
                        if (reminders == 1) wingmanString(R.string.companion_reminder_one, reminders)
                        else wingmanString(R.string.companion_reminder_many, reminders),
                        Modifier.heightIn(min = Space.touch).clickable(role = Role.Button, onClick = onReminders)
                            .wrapContentHeight().padding(horizontal = Space.xs),
                        style = MaterialTheme.typography.labelMedium,
                        color = p.ink
                    )
                }
            }
            if (upcoming.isNotEmpty()) {
                run { SectionLabel(wingmanString(R.string.companion_coming_up), Modifier.padding(top = Space.m)) { QuietAction(wingmanString(R.string.companion_all_reminders), onReminders) } }
                upcoming.forEach { task ->
                    Row(Modifier.fillMaxWidth().clickable(role = Role.Button, onClick = onReminders).padding(vertical = Space.xs),
                        verticalAlignment = Alignment.Top, horizontalArrangement = Arrangement.spacedBy(Space.l)) {
                        TimeStamp(task.nextRunAt, task.timezone, Modifier.width(timeColumn()))
                        Text(task.title, Modifier.weight(1f), style = MaterialTheme.typography.bodyLarge, color = p.ink)
                    }
                }
            }
            last?.let { conversation ->
                run { SectionLabel(wingmanString(R.string.companion_pick_up), Modifier.padding(top = Space.m)) }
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
            if (state.needsYou.isNotEmpty()) {
                NeedsYouPanel(
                    items = state.needsYou,
                    busy = state.busy,
                    onAccept = onAcceptTask,
                    onReopen = onReopenTask,
                    onOpenReminderHealth = onReminderHealth,
                    modifier = Modifier.padding(top = Space.m)
                )
            }
            run {
                Column(Modifier.padding(top = Space.section), verticalArrangement = Arrangement.spacedBy(Space.s)) {
                    Text(greeting, Modifier.semantics { heading() }, style = CompanionVoice.copy(fontSize = 30.sp, lineHeight = 38.sp), color = p.ink)
                    Text(when {
                        ready -> wingmanString(R.string.companion_prompt_ready)
                        state.connected -> wingmanString(R.string.companion_prompt_cloud_off)
                        else -> wingmanString(R.string.companion_prompt_no_provider)
                    }, style = CompanionVoice, color = p.inkMuted)
                }
            }
            if (!ready) run {
                PrimaryAction(
                    if (state.connected) wingmanString(R.string.companion_action_turn_on_cloud)
                    else wingmanString(R.string.companion_action_connect_provider),
                    onSettings,
                    Modifier.padding(top = Space.s)
                )
            }
        }
    }
}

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
                    wingmanString(R.string.companion_brief_footer),
                    modifier = Modifier.weight(1f),
                    color = p.inkMuted
                )
                StoneAction(
                    text = wingmanString(R.string.companion_brief_dismiss),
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
                        Fine(wingmanString(R.string.companion_waiting_provider), Modifier.semantics { liveRegion = LiveRegionMode.Polite })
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
                QuietAction(wingmanString(R.string.companion_load_earlier), vm::olderMessages, enabled = !state.busy && !state.sending, color = p.inkMuted)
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
            SelectionContainer {
                Text(message.content.ifBlank { wingmanString(R.string.companion_no_response_saved) }, style = CompanionVoice, color = p.ink)
            }
        }
        if (message.status != "complete") Row(verticalAlignment = Alignment.CenterVertically, horizontalArrangement = Arrangement.spacedBy(6.dp)) {
            StatusDot(p.danger, size = 6.dp)
            Fine(when (message.status) {
                "interrupted" -> wingmanString(R.string.companion_status_interrupted)
                "failed" -> wingmanString(R.string.companion_status_failed)
                else -> wingmanString(R.string.companion_status_unfinished)
            }, color = p.danger)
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
            placeholder = {
                Text(when {
                    ready -> wingmanString(R.string.companion_composer_message, companion)
                    connected -> wingmanString(R.string.companion_composer_cloud_off)
                    else -> wingmanString(R.string.companion_composer_connect)
                }, maxLines = 1)
            },
            maxLines = 6, textStyle = MaterialTheme.typography.bodyLarge,
            keyboardOptions = KeyboardOptions(capitalization = KeyboardCapitalization.Sentences, imeAction = ImeAction.Send),
            keyboardActions = KeyboardActions(onSend = { if (canSend) send() }),
            shape = RoundedCornerShape(18.dp), colors = fieldColors())
        val active = sending || canSend
        FilledIconButton(onClick = { if (sending) stop() else send() }, enabled = active, modifier = Modifier.size(52.dp),
            shape = RoundedCornerShape(16.dp),
            colors = IconButtonDefaults.filledIconButtonColors(containerColor = p.action, contentColor = p.onAction,
                disabledContainerColor = p.stone, disabledContentColor = p.inkFaint)) {
            Icon(if (sending) Glyphs.Stop else Glyphs.Send,
                if (sending) wingmanString(R.string.companion_stop_cd) else wingmanString(R.string.companion_send_cd),
                Modifier.size(22.dp))
        }
    }
}

/** Time first, date second: the shape people read reminders in. Tabular figures keep columns still. */
@Composable fun TimeStamp(seconds: Long?, zone: String, modifier: Modifier = Modifier) {
    val p = Wingman.palette
    Column(modifier) {
        if (seconds == null) { Fine(wingmanString(R.string.companion_no_time)); return@Column }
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

@Composable internal fun dayLabel(date: java.time.LocalDate): String {
    val today = java.time.LocalDate.now()
    return when (date) {
        today -> wingmanString(R.string.companion_day_today)
        today.plusDays(1) -> wingmanString(R.string.companion_day_tomorrow)
        today.minusDays(1) -> wingmanString(R.string.companion_day_yesterday)
        else -> java.time.format.DateTimeFormatter.ofPattern(if (date.year == today.year) "EEE d MMM" else "d MMM yyyy").format(date)
    }
}
