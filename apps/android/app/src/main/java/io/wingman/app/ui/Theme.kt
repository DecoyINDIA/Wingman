package io.wingman.app.ui

import android.animation.ValueAnimator
import androidx.compose.foundation.isSystemInDarkTheme
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Shapes
import androidx.compose.material3.Typography
import androidx.compose.material3.darkColorScheme
import androidx.compose.material3.lightColorScheme
import androidx.compose.runtime.Composable
import androidx.compose.runtime.CompositionLocalProvider
import androidx.compose.runtime.Immutable
import androidx.compose.runtime.ReadOnlyComposable
import androidx.compose.runtime.staticCompositionLocalOf
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.text.TextStyle
import androidx.compose.ui.text.font.Font
import androidx.compose.ui.text.font.FontFamily
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp
import io.wingman.app.R

/*
 * Quiet Intelligence, refined.
 *
 * Porcelain is the room, Stone is furniture inside it, Graphite is ink and
 * the hand that acts. Sage belongs to the companion alone: its mark, its
 * presence and anything it is doing for you. Sage never decorates.
 * All text pairs below were measured (WCAG relative luminance):
 *   graphite/porcelain 13.7:1, muted/porcelain 5.6:1, muted/stone 4.9:1,
 *   sage-ink/porcelain 5.8:1; night ink/canvas 14.1:1, muted 7.4:1, sage-ink 9.0:1.
 * Raw sage (#829A91) is 2.7:1 on porcelain, so it is used for marks and
 * state indicators only, never for text.
 */
@Immutable
data class WingmanPalette(
    val canvas: Color, val stone: Color, val stoneDeep: Color, val raised: Color,
    val ink: Color, val inkMuted: Color, val inkFaint: Color, val line: Color,
    val sage: Color, val sageInk: Color, val sageWash: Color,
    val action: Color, val onAction: Color, val danger: Color, val dangerWash: Color,
    val mark: Color, val dark: Boolean
)

val PorcelainPalette = WingmanPalette(
    canvas = Color(0xFFF5F3EE), stone = Color(0xFFE8E5DF), stoneDeep = Color(0xFFDCD8D0),
    raised = Color(0xFFFBFAF7), ink = Color(0xFF242628), inkMuted = Color(0xFF5E625F),
    inkFaint = Color(0xFF8B8E89), line = Color(0xFFDAD6CE),
    sage = Color(0xFF829A91), sageInk = Color(0xFF4D6359), sageWash = Color(0xFFE1E8E3),
    action = Color(0xFF242628), onAction = Color(0xFFF5F3EE),
    danger = Color(0xFFA3392F), dangerWash = Color(0xFFF3E1DC),
    mark = Color(0xFF242628), dark = false
)

val GraphitePalette = WingmanPalette(
    canvas = Color(0xFF1A1C1D), stone = Color(0xFF242628), stoneDeep = Color(0xFF2E3133),
    raised = Color(0xFF202223), ink = Color(0xFFECE9E2), inkMuted = Color(0xFFA7ABA6),
    inkFaint = Color(0xFF7C807C), line = Color(0xFF363A3B),
    sage = Color(0xFF829A91), sageInk = Color(0xFFA9C1B7), sageWash = Color(0xFF26302C),
    action = Color(0xFFECE9E2), onAction = Color(0xFF1A1C1D),
    danger = Color(0xFFE8A398), dangerWash = Color(0xFF3A2724),
    mark = Color(0xFFECE9E2), dark = true
)

private val LocalPalette = staticCompositionLocalOf { PorcelainPalette }

object Wingman {
    val palette: WingmanPalette @Composable @ReadOnlyComposable get() = LocalPalette.current
    /** System animator setting, read once per call site. Motion is state, never decoration. */
    val motion: Boolean get() = ValueAnimator.areAnimatorsEnabled()
}

/** Spacing on a 4 dp grid. Screen margin is 20 dp; sections breathe at 32 dp. */
object Space {
    val hair = 2.dp; val xs = 4.dp; val s = 8.dp; val m = 12.dp; val l = 16.dp
    val margin = 20.dp; val xl = 24.dp; val section = 32.dp; val xxl = 44.dp
    val touch = 48.dp; val readable = 640.dp
}

private val Poppins = FontFamily(
    Font(R.font.poppins_regular, FontWeight.Normal),
    Font(R.font.poppins_medium, FontWeight.Medium),
    Font(R.font.poppins_semibold, FontWeight.SemiBold)
)

/**
 * The companion's own voice. Its words are set in the device serif so that
 * what it says is distinguishable from interface chrome at a glance, without
 * labels, bubbles or color. Uses the platform face: no download, no APK weight.
 */
val CompanionVoice = TextStyle(fontFamily = FontFamily.Serif, fontSize = 17.sp, lineHeight = 27.sp, letterSpacing = 0.05.sp)

// Product scale, ~1.2 ratio. One sans family carries the interface.
private val Type = Typography(
    displaySmall = TextStyle(fontFamily = Poppins, fontWeight = FontWeight.SemiBold, fontSize = 30.sp, lineHeight = 37.sp, letterSpacing = (-0.6).sp),
    headlineLarge = TextStyle(fontFamily = Poppins, fontWeight = FontWeight.SemiBold, fontSize = 26.sp, lineHeight = 32.sp, letterSpacing = (-0.4).sp),
    headlineMedium = TextStyle(fontFamily = Poppins, fontWeight = FontWeight.SemiBold, fontSize = 22.sp, lineHeight = 28.sp, letterSpacing = (-0.2).sp),
    headlineSmall = TextStyle(fontFamily = Poppins, fontWeight = FontWeight.SemiBold, fontSize = 19.sp, lineHeight = 25.sp),
    titleLarge = TextStyle(fontFamily = Poppins, fontWeight = FontWeight.Medium, fontSize = 18.sp, lineHeight = 24.sp),
    titleMedium = TextStyle(fontFamily = Poppins, fontWeight = FontWeight.Medium, fontSize = 16.sp, lineHeight = 22.sp),
    titleSmall = TextStyle(fontFamily = Poppins, fontWeight = FontWeight.Medium, fontSize = 14.sp, lineHeight = 20.sp),
    bodyLarge = TextStyle(fontFamily = Poppins, fontSize = 16.sp, lineHeight = 24.sp),
    bodyMedium = TextStyle(fontFamily = Poppins, fontSize = 14.sp, lineHeight = 21.sp),
    bodySmall = TextStyle(fontFamily = Poppins, fontSize = 13.sp, lineHeight = 19.sp),
    labelLarge = TextStyle(fontFamily = Poppins, fontWeight = FontWeight.Medium, fontSize = 15.sp, lineHeight = 20.sp, letterSpacing = 0.1.sp),
    labelMedium = TextStyle(fontFamily = Poppins, fontWeight = FontWeight.Medium, fontSize = 13.sp, lineHeight = 18.sp, letterSpacing = 0.1.sp),
    labelSmall = TextStyle(fontFamily = Poppins, fontWeight = FontWeight.Medium, fontSize = 12.sp, lineHeight = 16.sp, letterSpacing = 0.2.sp)
)

// Restrained geometry: fields and rows 10, sheets and panels 16. No pills on containers.
private val Form = Shapes(
    extraSmall = RoundedCornerShape(6.dp), small = RoundedCornerShape(10.dp),
    medium = RoundedCornerShape(14.dp), large = RoundedCornerShape(18.dp),
    extraLarge = RoundedCornerShape(24.dp)
)

private fun scheme(p: WingmanPalette) = if (p.dark) darkColorScheme(
    primary = p.ink, onPrimary = p.canvas, primaryContainer = p.sageWash, onPrimaryContainer = p.ink,
    secondary = p.sageInk, onSecondary = p.canvas, secondaryContainer = p.sageWash, onSecondaryContainer = p.ink,
    tertiary = p.sageInk, onTertiary = p.canvas, tertiaryContainer = p.sageWash, onTertiaryContainer = p.ink,
    background = p.canvas, onBackground = p.ink, surface = p.canvas, onSurface = p.ink,
    surfaceVariant = p.stone, onSurfaceVariant = p.inkMuted,
    surfaceContainerLowest = p.canvas, surfaceContainerLow = p.raised, surfaceContainer = p.stone,
    surfaceContainerHigh = p.stoneDeep, surfaceContainerHighest = p.stoneDeep,
    inverseSurface = p.ink, inverseOnSurface = p.canvas, inversePrimary = p.sage,
    outline = p.inkFaint, outlineVariant = p.line, error = p.danger, onError = p.canvas,
    errorContainer = p.dangerWash, onErrorContainer = p.ink, scrim = Color(0xCC000000)
) else lightColorScheme(
    primary = p.ink, onPrimary = p.canvas, primaryContainer = p.sageWash, onPrimaryContainer = p.ink,
    secondary = p.sageInk, onSecondary = p.canvas, secondaryContainer = p.sageWash, onSecondaryContainer = p.ink,
    tertiary = p.sageInk, onTertiary = p.canvas, tertiaryContainer = p.sageWash, onTertiaryContainer = p.ink,
    background = p.canvas, onBackground = p.ink, surface = p.canvas, onSurface = p.ink,
    surfaceVariant = p.stone, onSurfaceVariant = p.inkMuted,
    surfaceContainerLowest = p.raised, surfaceContainerLow = p.raised, surfaceContainer = p.stone,
    surfaceContainerHigh = p.raised, surfaceContainerHighest = p.stoneDeep,
    inverseSurface = p.ink, inverseOnSurface = p.canvas, inversePrimary = p.sage,
    outline = p.inkFaint, outlineVariant = p.line, error = p.danger, onError = p.canvas,
    errorContainer = p.dangerWash, onErrorContainer = p.ink, scrim = Color(0x99242628)
)

@Composable fun WingmanTheme(content: @Composable () -> Unit) {
    val palette = if (isSystemInDarkTheme()) GraphitePalette else PorcelainPalette
    CompositionLocalProvider(LocalPalette provides palette) {
        MaterialTheme(colorScheme = scheme(palette), typography = Type, shapes = Form, content = content)
    }
}
