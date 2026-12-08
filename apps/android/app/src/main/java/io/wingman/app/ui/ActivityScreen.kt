package io.wingman.app.ui

import androidx.compose.foundation.layout.*
import androidx.compose.foundation.lazy.LazyColumn
import androidx.compose.foundation.lazy.items
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.ui.Modifier
import androidx.compose.ui.unit.dp
import io.wingman.app.R
import io.wingman.app.WingmanState
import java.time.Instant
import java.time.ZoneId
import java.time.format.DateTimeFormatter

internal fun activityLabel(kind: String) = kind.replace('_', ' ').replace('.', ' ').replaceFirstChar { it.uppercase() }

/** A plain ledger of what happened, grouped by day. It never holds conversation text or keys. */
@Composable fun ActivityScreen(state: WingmanState, onSettings: () -> Unit) {
    val p = Wingman.palette
    val zone = ZoneId.systemDefault()
    val days = state.activity.groupBy { Instant.ofEpochSecond(it.createdAt).atZone(zone).toLocalDate() }
    val clock = DateTimeFormatter.ofPattern("h:mm a")
    Column(Modifier.fillMaxSize()) {
        TabHeader(wingmanString(R.string.nav_activity), onSettings)
        LazyColumn(
            Modifier.fillMaxSize(),
            contentPadding = PaddingValues(start = Space.margin, end = Space.margin, top = Space.xs, bottom = Space.xl),
            verticalArrangement = Arrangement.spacedBy(Space.s)
        ) {
            item { Muted(wingmanString(R.string.activity_subtitle)) }
            if (state.activity.isEmpty()) item {
                EmptyState(wingmanString(R.string.activity_empty_title), wingmanString(R.string.activity_empty_detail))
            }
            days.forEach { (day, events) ->
                item(key = "day-$day") { SectionLabel(dayLabel(day), Modifier.padding(top = Space.l)) }
                items(events, key = { it.id }) { event ->
                    Row(Modifier.fillMaxWidth().padding(vertical = Space.s), horizontalArrangement = Arrangement.spacedBy(Space.l)) {
                        Text(
                            clock.format(Instant.ofEpochSecond(event.createdAt).atZone(zone)),
                            Modifier.width(timeColumn(64)).padding(top = 2.dp),
                            style = MaterialTheme.typography.bodySmall.copy(fontFeatureSettings = "tnum"),
                            color = p.inkMuted
                        )
                        Column(Modifier.weight(1f), verticalArrangement = Arrangement.spacedBy(2.dp)) {
                            Text(activityLabel(event.kind), style = MaterialTheme.typography.labelMedium, color = p.sageInk)
                            Text(event.summary, style = MaterialTheme.typography.bodyMedium, color = p.ink)
                        }
                    }
                }
            }
        }
    }
}
