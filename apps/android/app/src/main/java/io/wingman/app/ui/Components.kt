package io.wingman.app.ui

import androidx.compose.foundation.Canvas
import androidx.compose.foundation.Image
import androidx.compose.foundation.isSystemInDarkTheme
import androidx.compose.ui.res.painterResource
import io.wingman.app.R
import androidx.compose.foundation.BorderStroke
import androidx.compose.foundation.background
import androidx.compose.foundation.layout.*
import androidx.compose.foundation.shape.CircleShape
import androidx.compose.material3.*
import androidx.compose.runtime.Composable
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.geometry.Offset
import androidx.compose.ui.geometry.Size
import androidx.compose.ui.graphics.drawscope.Stroke
import androidx.compose.ui.platform.LocalConfiguration
import androidx.compose.ui.semantics.heading
import androidx.compose.ui.semantics.contentDescription
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp

@Composable fun WingMark(modifier: Modifier = Modifier, decorative: Boolean = false, inverse: Boolean = false, small: Boolean = false) {
    val dark = isSystemInDarkTheme() xor inverse
    Image(
        painter = painterResource(if (small) {
            if (dark) R.drawable.wingman_flat_dark else R.drawable.wingman_flat_light
        } else if (dark) R.drawable.wingman_mark_dark else R.drawable.wingman_mark_light),
        contentDescription = if (decorative) null else "Wingman",
        modifier = modifier
    )
}
@Composable fun Panel(modifier: Modifier = Modifier, content: @Composable ColumnScope.() -> Unit) {
    Surface(modifier.fillMaxWidth(), color = MaterialTheme.colorScheme.surfaceContainerLow,
        shape = MaterialTheme.shapes.medium, border = BorderStroke(1.dp, MaterialTheme.colorScheme.outlineVariant)) {
        Column(Modifier.padding(16.dp), verticalArrangement = Arrangement.spacedBy(12.dp), content = content)
    }
}

@Composable fun PageHeading(title: String, detail: String) {
    Column(verticalArrangement = Arrangement.spacedBy(8.dp)) {
        Text(title, style = MaterialTheme.typography.headlineLarge, modifier = Modifier.semantics { heading() })
        Muted(detail)
    }
}

@Composable fun RecordEntry(content: @Composable ColumnScope.() -> Unit) {
    HorizontalDivider()
    Column(Modifier.fillMaxWidth().padding(top = 14.dp), verticalArrangement = Arrangement.spacedBy(8.dp),
        content = content)
}

@Composable fun DisplayHeading(title: String) {
    val type = MaterialTheme.typography.displayLarge
    val compact = LocalConfiguration.current.screenWidthDp < 380
    Text(title, style = if (compact) type.copy(fontSize = 36.sp, lineHeight = 39.sp, letterSpacing = (-1.4).sp) else type,
        modifier = Modifier.semantics { heading() })
}

@Composable fun PresenceBand(label: String, connected: Boolean, mark: Modifier) {
    val colors = MaterialTheme.colorScheme
    val compact = LocalConfiguration.current.screenWidthDp < 380
    Surface(shape = MaterialTheme.shapes.large, color = colors.inverseSurface,
        contentColor = colors.inverseOnSurface, modifier = Modifier.fillMaxWidth()) {
        Box(Modifier.fillMaxWidth().heightIn(min = if (compact) 80.dp else 100.dp)) {
            if (isSystemInDarkTheme()) {
                Canvas(Modifier.matchParentSize()) {
                    val center = Offset(size.width * .84f, size.height * .5f)
                    repeat(4) { index ->
                        val radius = (index + 1) * size.height * .22f
                        drawArc(colors.inverseOnSurface.copy(alpha = .18f), 143f, 88f, false,
                            center - Offset(radius, radius), Size(radius * 2, radius * 2), style = Stroke(1.dp.toPx()))
                        drawArc(colors.inverseOnSurface.copy(alpha = .18f), -37f, 88f, false,
                            center - Offset(radius, radius), Size(radius * 2, radius * 2), style = Stroke(1.dp.toPx()))
                    }
                }
            }
            Row(Modifier.fillMaxWidth().padding(horizontal = 16.dp, vertical = 12.dp), verticalAlignment = Alignment.CenterVertically,
                horizontalArrangement = Arrangement.spacedBy(12.dp)) {
                Box(Modifier.size(7.dp).clip(CircleShape).background(if (connected) ElectricViolet else colors.outline))
                Text(label, Modifier.weight(1f), style = MaterialTheme.typography.labelLarge)
                WingMark(mark.size(if (compact) 48.dp else 56.dp), decorative = true, inverse = true, small = compact)
            }
        }
    }
}

@Composable fun CompanionIdentity(name: String, mark: Modifier, detail: String? = null) {
    Row(verticalAlignment = Alignment.CenterVertically, horizontalArrangement = Arrangement.spacedBy(12.dp)) {
        WingMark(mark.size(44.dp), decorative = true, small = true)
        Column(Modifier.weight(1f), verticalArrangement = Arrangement.spacedBy(3.dp)) {
            Text(name, style = MaterialTheme.typography.titleMedium)
            detail?.let { Muted(it) }
        }
    }
}
@Composable fun SectionTitle(title: String, trailing: (@Composable () -> Unit)? = null) {
    Row(Modifier.fillMaxWidth(), horizontalArrangement = Arrangement.SpaceBetween,
        verticalAlignment = androidx.compose.ui.Alignment.CenterVertically) {
        Text(title, style = MaterialTheme.typography.titleMedium, modifier = Modifier.weight(1f).semantics { heading() })
        trailing?.invoke()
    }
}
@Composable fun Muted(text: String, modifier: Modifier = Modifier) {
    Text(text, modifier, style = MaterialTheme.typography.bodyMedium, color = MaterialTheme.colorScheme.onSurfaceVariant)
}
@Composable fun SettingToggle(title: String, detail: String, checked: Boolean, enabled: Boolean = true, onChange: (Boolean) -> Unit) {
    Row(Modifier.fillMaxWidth().padding(vertical = 6.dp), horizontalArrangement = Arrangement.spacedBy(16.dp),
        verticalAlignment = androidx.compose.ui.Alignment.CenterVertically) {
        Column(Modifier.weight(1f)) { Text(title, style = MaterialTheme.typography.bodyLarge); Muted(detail) }
        Switch(checked, onChange, enabled = enabled, modifier = Modifier.semantics { contentDescription = title })
    }
}
