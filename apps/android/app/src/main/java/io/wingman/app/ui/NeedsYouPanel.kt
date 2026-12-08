package io.wingman.app.ui

import androidx.compose.foundation.BorderStroke
import androidx.compose.foundation.layout.*
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.text.KeyboardOptions
import androidx.compose.foundation.verticalScroll
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Surface
import androidx.compose.material3.Text
import androidx.compose.runtime.*
import androidx.compose.runtime.saveable.rememberSaveable
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.semantics.heading
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.text.input.KeyboardCapitalization
import androidx.compose.ui.unit.dp
import io.wingman.app.R
import io.wingman.app.core.NeedsYouItem

@OptIn(ExperimentalLayoutApi::class)
@Composable fun NeedsYouPanel(
    items: List<NeedsYouItem>,
    busy: Boolean,
    onAccept: (String) -> Unit,
    onReopen: (String, String) -> Unit,
    onOpenReminderHealth: () -> Unit,
    modifier: Modifier = Modifier
) {
    if (items.isEmpty()) return
    val p = Wingman.palette
    var reopeningItem by remember { mutableStateOf<NeedsYouItem?>(null) }

    Column(
        modifier = modifier.fillMaxWidth(),
        verticalArrangement = Arrangement.spacedBy(Space.s)
    ) {
        SectionLabel(wingmanString(R.string.needs_you_title, items.size))
        items.forEach { item ->
            Surface(
                modifier = Modifier.fillMaxWidth(),
                color = if (item.isBlockedReminder) p.dangerWash else p.raised,
                shape = MaterialTheme.shapes.medium,
                border = BorderStroke(1.dp, p.line)
            ) {
                Column(
                    modifier = Modifier.padding(Space.l),
                    verticalArrangement = Arrangement.spacedBy(Space.s)
                ) {
                    Row(
                        verticalAlignment = Alignment.CenterVertically,
                        horizontalArrangement = Arrangement.spacedBy(Space.s)
                    ) {
                        StatusDot(if (item.isBlockedReminder) p.danger else p.sage)
                        Text(
                            item.title,
                            modifier = Modifier.weight(1f).semantics { heading() },
                            style = MaterialTheme.typography.titleMedium,
                            color = p.ink
                        )
                    }
                    Fine(
                        if (item.isBlockedReminder) wingmanString(R.string.needs_you_blocked_reminder)
                        else wingmanString(R.string.needs_you_awaiting_acceptance),
                        color = if (item.isBlockedReminder) p.danger else p.sageInk
                    )
                    Text(
                        item.detail,
                        style = MaterialTheme.typography.bodyMedium,
                        color = p.inkMuted
                    )
                    FlowRow(
                        horizontalArrangement = Arrangement.spacedBy(Space.s),
                        verticalArrangement = Arrangement.spacedBy(Space.s)
                    ) {
                        if (item.isAwaitingAcceptance) {
                            StoneAction(
                                text = wingmanString(R.string.needs_you_accept),
                                onClick = { onAccept(item.taskId) },
                                enabled = !busy
                            )
                            QuietAction(
                                text = wingmanString(R.string.needs_you_reopen),
                                onClick = { reopeningItem = item },
                                enabled = !busy,
                                color = p.inkMuted
                            )
                        } else if (item.isBlockedReminder) {
                            QuietAction(
                                text = wingmanString(R.string.needs_you_reminder_health),
                                onClick = onOpenReminderHealth,
                                enabled = !busy,
                                color = p.danger
                            )
                        }
                    }
                }
            }
        }
    }

    reopeningItem?.let { item ->
        var note by rememberSaveable(item.id) { mutableStateOf("") }
        WingmanDialog(
            title = wingmanString(R.string.needs_you_reopen_title),
            onDismiss = { reopeningItem = null },
            confirm = {
                QuietAction(
                    text = wingmanString(R.string.needs_you_reopen_confirm),
                    onClick = {
                        val trimmed = note.trim()
                        if (trimmed.isNotEmpty()) {
                            onReopen(item.taskId, trimmed)
                            reopeningItem = null
                        }
                    },
                    enabled = note.isNotBlank() && !busy
                )
            },
            dismiss = {
                QuietAction(
                    text = wingmanString(R.string.action_cancel),
                    onClick = { reopeningItem = null },
                    color = p.inkMuted
                )
            }
        ) {
            Column(
                modifier = Modifier.verticalScroll(rememberScrollState()),
                verticalArrangement = Arrangement.spacedBy(Space.m)
            ) {
                Text(item.title, style = MaterialTheme.typography.titleMedium, color = p.ink)
                Fine(wingmanString(R.string.needs_you_reopen_hint), color = p.inkMuted)
                WingmanField(
                    value = note,
                    onChange = { note = it.take(2048) },
                    label = wingmanString(R.string.needs_you_reopen_note_label),
                    minLines = 2,
                    maxLines = 4,
                    keyboardOptions = KeyboardOptions(capitalization = KeyboardCapitalization.Sentences)
                )
            }
        }
    }
}
