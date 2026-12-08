package io.wingman.app.ui

import android.content.Context
import android.content.res.Configuration
import androidx.annotation.StringRes
import androidx.compose.animation.core.*
import androidx.compose.foundation.Canvas
import androidx.compose.foundation.background
import androidx.compose.foundation.interaction.MutableInteractionSource
import androidx.compose.foundation.interaction.collectIsPressedAsState
import androidx.compose.foundation.layout.*
import androidx.compose.foundation.selection.toggleable
import androidx.compose.foundation.shape.CircleShape
import androidx.compose.material3.*
import androidx.compose.runtime.*
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.draw.scale
import androidx.compose.ui.geometry.Offset
import androidx.compose.ui.geometry.Size
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.drawscope.rotate
import androidx.compose.ui.graphics.drawscope.scale
import androidx.compose.ui.graphics.drawscope.translate
import androidx.compose.ui.graphics.vector.ImageVector
import androidx.compose.ui.graphics.vector.PathParser
import androidx.compose.ui.platform.LocalConfiguration
import androidx.compose.ui.platform.LocalContext
import androidx.compose.ui.semantics.Role
import androidx.compose.ui.semantics.contentDescription
import androidx.compose.ui.semantics.heading
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.text.input.VisualTransformation
import androidx.compose.ui.text.style.TextOverflow
import androidx.compose.ui.unit.Dp
import androidx.compose.ui.unit.dp
import androidx.compose.foundation.text.KeyboardActions
import androidx.compose.foundation.text.KeyboardOptions
import java.util.Locale

private val LocalWingmanStringsContext = staticCompositionLocalOf<Context?> { null }

/** Provides runtime EN/HI string resolution independent of system locale while honoring values/ and values-hi/. */
@Composable fun ProvideWingmanLanguage(uiLanguage: String, content: @Composable () -> Unit) {
    val base = LocalContext.current
    val currentConfig = LocalConfiguration.current
    val localized = remember(base, currentConfig, uiLanguage) {
        val locale = if (uiLanguage == "hi") Locale.forLanguageTag("hi") else Locale.ENGLISH
        val config = Configuration(currentConfig).apply { setLocale(locale) }
        base.createConfigurationContext(config)
    }
    CompositionLocalProvider(LocalWingmanStringsContext provides localized, content = content)
}

@Composable fun wingmanString(@StringRes id: Int): String {
    val ctx = LocalWingmanStringsContext.current ?: LocalContext.current
    return ctx.getString(id)
}

@Composable fun wingmanString(@StringRes id: Int, vararg args: Any): String {
    val ctx = LocalWingmanStringsContext.current ?: LocalContext.current
    return ctx.getString(id, *args)
}

/* ---------- The mark ---------- */

/** What the companion is doing right now. The mark only moves to say so. */
enum class Presence { Resting, Attending, Away }

private val StoneOne = PathParser().parsePathString(
    "M9.4 4.2C13.6 4.2 16.2 7.3 16.2 11.6C16.2 16.2 13.4 19.8 9.2 19.8C5.2 19.8 2.6 16.8 2.6 12.6C2.6 7.8 5.4 4.2 9.4 4.2Z"
).toPath()

/**
 * The pair: a person's stone and, at its shoulder, the companion's smaller
 * sage stone. Resting is still. Attending (a reply is being written) leans the
 * companion's stone toward yours and back, once every 1.6 s. Away (no AI
 * provider) dims the companion's stone: it still keeps your memory and
 * reminders, but cannot reply.
 */
@Composable fun PairMark(
    modifier: Modifier = Modifier, presence: Presence = Presence.Resting,
    ink: Color = Wingman.palette.mark, companion: Color = Wingman.palette.sage, description: String? = null
) {
    val animate = presence == Presence.Attending && Wingman.motion
    val lean = if (animate) {
        rememberInfiniteTransition(label = "presence").animateFloat(
            0f, 1f, infiniteRepeatable(tween(800, easing = FastOutSlowInEasing), RepeatMode.Reverse), label = "lean"
        ).value
    } else 0f
    val awayFade by animateFloatAsState(if (presence == Presence.Away) 1f else 0f, tween(220), label = "away")
    Canvas(modifier.then(if (description != null) Modifier.semantics { contentDescription = description } else Modifier)) {
        val unit = size.minDimension / 24f
        translate((size.width - 24f * unit) / 2f, (size.height - 24f * unit) / 2f) {
            scale(unit, unit, pivot = Offset.Zero) {
                drawPath(StoneOne, ink)
                translate(19.2f - lean * 0.7f, 14.8f - lean * 0.5f) {
                    rotate(12f - lean * 6f, pivot = Offset.Zero) {
                        val r = Size(5.2f + lean * 0.3f, 8f + lean * 0.3f)
                        val tl = Offset(-r.width / 2f, -r.height / 2f)
                        // Away: the companion's stone dims. It is still here; it just can't think aloud.
                        drawOval(companion.copy(alpha = 1f - awayFade * .62f), tl, r)
                    }
                }
            }
        }
    }
}

/* ---------- Type helpers ---------- */

@Composable fun ScreenTitle(title: String, modifier: Modifier = Modifier) {
    Text(title, modifier.semantics { heading() }, style = MaterialTheme.typography.headlineLarge, color = Wingman.palette.ink)
}

@Composable fun PageHeading(title: String, detail: String) {
    Column(verticalArrangement = Arrangement.spacedBy(Space.s)) {
        ScreenTitle(title)
        Muted(detail)
    }
}

@Composable fun SectionLabel(text: String, modifier: Modifier = Modifier, trailing: (@Composable () -> Unit)? = null) {
    Row(modifier.fillMaxWidth().heightIn(min = 32.dp), verticalAlignment = Alignment.CenterVertically) {
        Text(text, Modifier.weight(1f).semantics { heading() }, style = MaterialTheme.typography.titleSmall,
            color = Wingman.palette.inkMuted)
        trailing?.invoke()
    }
}

@Composable fun Muted(text: String, modifier: Modifier = Modifier) {
    Text(text, modifier, style = MaterialTheme.typography.bodyMedium, color = Wingman.palette.inkMuted)
}

@Composable fun Fine(text: String, modifier: Modifier = Modifier, color: Color = Wingman.palette.inkMuted) {
    Text(text, modifier, style = MaterialTheme.typography.bodySmall, color = color)
}

/* ---------- Actions ---------- */

@Composable private fun pressScale(source: MutableInteractionSource): Float {
    val pressed by source.collectIsPressedAsState()
    return animateFloatAsState(if (pressed && Wingman.motion) .97f else 1f, tween(120), label = "press").value
}

/** The one action that matters on a surface. Graphite in daylight, porcelain at night. */
@Composable fun PrimaryAction(
    text: String, onClick: () -> Unit, modifier: Modifier = Modifier, enabled: Boolean = true,
    working: Boolean = false, fill: Boolean = false
) {
    val p = Wingman.palette
    val source = remember { MutableInteractionSource() }
    Button(onClick, modifier.then(if (fill) Modifier.fillMaxWidth() else Modifier).heightIn(min = 52.dp).scale(pressScale(source)),
        enabled = enabled && !working, interactionSource = source, shape = MaterialTheme.shapes.small,
        colors = ButtonDefaults.buttonColors(containerColor = p.action, contentColor = p.onAction,
            disabledContainerColor = p.stoneDeep, disabledContentColor = p.inkMuted),
        contentPadding = PaddingValues(horizontal = 22.dp, vertical = 14.dp)) {
        if (working) {
            CircularProgressIndicator(Modifier.size(16.dp), color = p.inkMuted, strokeWidth = 2.dp)
            Spacer(Modifier.width(Space.s))
        }
        Text(text, style = MaterialTheme.typography.labelLarge)
    }
}

/** A secondary action on a stone tile: present, never competing. */
@Composable fun StoneAction(
    text: String, onClick: () -> Unit, modifier: Modifier = Modifier, enabled: Boolean = true, glyph: ImageVector? = null
) {
    val p = Wingman.palette
    val source = remember { MutableInteractionSource() }
    Button(onClick, modifier.heightIn(min = Space.touch).scale(pressScale(source)), enabled = enabled, interactionSource = source,
        shape = MaterialTheme.shapes.small,
        colors = ButtonDefaults.buttonColors(containerColor = p.stone, contentColor = p.ink,
            disabledContainerColor = p.stone.copy(alpha = .5f), disabledContentColor = p.inkFaint),
        contentPadding = PaddingValues(start = if (glyph != null) 14.dp else 18.dp, end = 18.dp, top = 10.dp, bottom = 10.dp)) {
        glyph?.let { Icon(it, null, Modifier.size(20.dp)); Spacer(Modifier.width(Space.s)) }
        Text(text, style = MaterialTheme.typography.labelLarge)
    }
}

/** Text-only action. Ink, medium weight; sage is reserved for the companion. */
@Composable fun QuietAction(text: String, onClick: () -> Unit, modifier: Modifier = Modifier, enabled: Boolean = true,
                            color: Color = Wingman.palette.ink) {
    TextButton(onClick, modifier.heightIn(min = Space.touch), enabled = enabled, shape = MaterialTheme.shapes.small,
        colors = ButtonDefaults.textButtonColors(contentColor = color, disabledContentColor = Wingman.palette.inkFaint),
        contentPadding = PaddingValues(horizontal = 12.dp)) {
        Text(text, style = MaterialTheme.typography.labelLarge)
    }
}

@Composable fun GlyphButton(glyph: ImageVector, description: String, onClick: () -> Unit, modifier: Modifier = Modifier,
                            enabled: Boolean = true, tint: Color = Wingman.palette.ink) {
    IconButton(onClick, modifier.size(Space.touch), enabled = enabled,
        colors = IconButtonDefaults.iconButtonColors(contentColor = tint, disabledContentColor = Wingman.palette.inkFaint)) {
        Icon(glyph, description, Modifier.size(22.dp))
    }
}

/* ---------- Fields ---------- */

@Composable fun fieldColors() = Wingman.palette.let { p ->
    TextFieldDefaults.colors(
        focusedContainerColor = p.stone, unfocusedContainerColor = p.stone, disabledContainerColor = p.stone.copy(alpha = .6f),
        errorContainerColor = p.dangerWash,
        focusedIndicatorColor = Color.Transparent, unfocusedIndicatorColor = Color.Transparent,
        disabledIndicatorColor = Color.Transparent, errorIndicatorColor = Color.Transparent,
        focusedLabelColor = p.sageInk, unfocusedLabelColor = p.inkMuted, disabledLabelColor = p.inkFaint,
        focusedTextColor = p.ink, unfocusedTextColor = p.ink, disabledTextColor = p.inkMuted,
        cursorColor = p.ink, focusedPlaceholderColor = p.inkMuted, unfocusedPlaceholderColor = p.inkMuted,
        focusedSupportingTextColor = p.inkMuted, unfocusedSupportingTextColor = p.inkMuted,
        focusedLeadingIconColor = p.inkMuted, unfocusedLeadingIconColor = p.inkMuted
    )
}

/** Filled stone field. No underline, no outline; focus is carried by the label. */
@Composable fun WingmanField(
    value: String, onChange: (String) -> Unit, label: String, modifier: Modifier = Modifier,
    placeholder: String? = null, supporting: String? = null, singleLine: Boolean = false, minLines: Int = 1,
    maxLines: Int = if (singleLine) 1 else 6, enabled: Boolean = true, leading: ImageVector? = null,
    keyboardOptions: KeyboardOptions = KeyboardOptions.Default, keyboardActions: KeyboardActions = KeyboardActions.Default,
    visualTransformation: VisualTransformation = VisualTransformation.None
) {
    TextField(value, onChange, modifier.fillMaxWidth(), enabled = enabled, singleLine = singleLine,
        minLines = minLines, maxLines = maxLines, label = { Text(label, maxLines = 1, overflow = TextOverflow.Ellipsis) },
        placeholder = placeholder?.let { { Text(it) } }, supportingText = supporting?.let { { Text(it) } },
        leadingIcon = leading?.let { { Icon(it, null, Modifier.size(20.dp)) } },
        keyboardOptions = keyboardOptions, keyboardActions = keyboardActions, visualTransformation = visualTransformation,
        shape = MaterialTheme.shapes.small, colors = fieldColors(), textStyle = MaterialTheme.typography.bodyLarge)
}

/* ---------- Surfaces ---------- */

/** A grouped block on raised porcelain with a hairline. Used for settings groups, never nested. */
@Composable fun Panel(modifier: Modifier = Modifier, content: @Composable ColumnScope.() -> Unit) {
    val p = Wingman.palette
    Surface(modifier.fillMaxWidth(), color = p.raised, shape = MaterialTheme.shapes.medium,
        border = androidx.compose.foundation.BorderStroke(1.dp, p.line)) {
        Column(Modifier.padding(horizontal = Space.l, vertical = Space.l), verticalArrangement = Arrangement.spacedBy(Space.m), content = content)
    }
}

@Composable fun Hairline(modifier: Modifier = Modifier) { HorizontalDivider(modifier, 1.dp, Wingman.palette.line) }

/** A small status dot; sage means the companion is involved. */
@Composable fun StatusDot(color: Color, modifier: Modifier = Modifier, size: Dp = 7.dp) {
    Box(modifier.size(size).clip(CircleShape).background(color))
}

/** A teaching empty state: what this place is, and the first step. */
@Composable fun EmptyState(title: String, detail: String, modifier: Modifier = Modifier, action: (@Composable () -> Unit)? = null) {
    Column(modifier.fillMaxWidth().padding(vertical = Space.l), verticalArrangement = Arrangement.spacedBy(Space.s)) {
        Text(title, style = MaterialTheme.typography.titleLarge, color = Wingman.palette.ink)
        Muted(detail)
        action?.let { Spacer(Modifier.height(Space.xs)); it() }
    }
}

@Composable fun SettingToggle(title: String, detail: String, checked: Boolean, enabled: Boolean = true, onChange: (Boolean) -> Unit) {
    val p = Wingman.palette
    Row(Modifier.fillMaxWidth().heightIn(min = Space.touch).padding(vertical = Space.xs), horizontalArrangement = Arrangement.spacedBy(Space.l),
        verticalAlignment = Alignment.CenterVertically) {
        Column(Modifier.weight(1f), verticalArrangement = Arrangement.spacedBy(2.dp)) {
            Text(title, style = MaterialTheme.typography.titleMedium, color = if (enabled) p.ink else p.inkMuted)
            Fine(detail)
        }
        Switch(checked, onChange, enabled = enabled, modifier = Modifier.semantics { contentDescription = title },
            colors = SwitchDefaults.colors(
                checkedTrackColor = p.sageInk, checkedThumbColor = p.canvas, checkedBorderColor = p.sageInk,
                uncheckedTrackColor = p.stone, uncheckedThumbColor = p.inkMuted, uncheckedBorderColor = p.inkFaint
            ))
    }
}

@Composable fun WingmanCheckboxRow(
    title: String,
    detail: String,
    checked: Boolean,
    onCheckedChange: (Boolean) -> Unit,
    modifier: Modifier = Modifier,
    enabled: Boolean = true
) {
    val p = Wingman.palette
    Row(
        modifier
            .fillMaxWidth()
            .heightIn(min = Space.touch)
            .toggleable(value = checked, enabled = enabled, role = Role.Checkbox, onValueChange = onCheckedChange)
            .padding(vertical = Space.xs),
        horizontalArrangement = Arrangement.spacedBy(Space.m),
        verticalAlignment = Alignment.Top
    ) {
        Checkbox(
            checked = checked,
            onCheckedChange = null,
            enabled = enabled,
            colors = CheckboxDefaults.colors(
                checkedColor = p.sageInk,
                checkmarkColor = p.canvas,
                uncheckedColor = p.inkMuted
            )
        )
        Column(Modifier.weight(1f), verticalArrangement = Arrangement.spacedBy(2.dp)) {
            Text(title, style = MaterialTheme.typography.titleMedium, color = if (enabled) p.ink else p.inkMuted)
            Fine(detail)
        }
    }
}

/** Choice chip in the same stone vocabulary as fields, meeting the 48 dp touch-target floor. */
@Composable fun Choice(label: String, selected: Boolean, onClick: () -> Unit, enabled: Boolean = true) {
    val p = Wingman.palette
    FilterChip(selected, onClick, label = { Text(label, style = MaterialTheme.typography.labelMedium) }, enabled = enabled,
        shape = MaterialTheme.shapes.small, modifier = Modifier.heightIn(min = Space.touch),
        colors = FilterChipDefaults.filterChipColors(
            containerColor = p.stone, labelColor = p.ink, selectedContainerColor = p.action, selectedLabelColor = p.onAction,
            disabledContainerColor = p.stone.copy(alpha = .5f), disabledLabelColor = p.inkFaint
        ), border = null)
}

/** Standard Android dialog in Wingman's materials. Buttons say what they do. */
@Composable fun WingmanDialog(
    title: String, onDismiss: () -> Unit, confirm: @Composable () -> Unit, dismiss: (@Composable () -> Unit)? = null,
    body: @Composable () -> Unit
) {
    val p = Wingman.palette
    AlertDialog(onDismissRequest = onDismiss, confirmButton = confirm, dismissButton = dismiss,
        title = { Text(title, style = MaterialTheme.typography.headlineSmall) }, text = body,
        containerColor = p.raised, titleContentColor = p.ink, textContentColor = p.inkMuted,
        shape = MaterialTheme.shapes.large, tonalElevation = 0.dp)
}
