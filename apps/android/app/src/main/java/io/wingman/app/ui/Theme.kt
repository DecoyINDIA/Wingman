package io.wingman.app.ui

import androidx.compose.foundation.isSystemInDarkTheme
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Typography
import androidx.compose.material3.darkColorScheme
import androidx.compose.material3.lightColorScheme
import androidx.compose.runtime.Composable
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.text.TextStyle
import androidx.compose.ui.text.font.FontFamily
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.unit.sp

private val Light = lightColorScheme(
    primary = Color(0xFF285F54), onPrimary = Color(0xFFF8FAF5),
    primaryContainer = Color(0xFFDCEBE2), onPrimaryContainer = Color(0xFF153D33),
    secondary = Color(0xFF855B3C), secondaryContainer = Color(0xFFF1E3D3),
    background = Color(0xFFF5F4EE), onBackground = Color(0xFF19221E),
    surface = Color(0xFFF5F4EE), onSurface = Color(0xFF19221E),
    surfaceContainer = Color(0xFFEBEEE6), surfaceContainerLow = Color(0xFFFDFCF7),
    surfaceVariant = Color(0xFFE5E9DF), onSurfaceVariant = Color(0xFF505C53),
    outline = Color(0xFF7C897E), outlineVariant = Color(0xFFD5DBD0)
)
private val Dark = darkColorScheme(
    primary = Color(0xFFA0D0BB), onPrimary = Color(0xFF103A2D),
    primaryContainer = Color(0xFF244E40), onPrimaryContainer = Color(0xFFD3EDE0),
    secondary = Color(0xFFDFB895), secondaryContainer = Color(0xFF4A3728),
    background = Color(0xFF121A16), onBackground = Color(0xFFE4E9DF),
    surface = Color(0xFF121A16), onSurface = Color(0xFFE4E9DF),
    surfaceContainer = Color(0xFF202B24), surfaceContainerLow = Color(0xFF18221C),
    surfaceVariant = Color(0xFF334238), onSurfaceVariant = Color(0xFFBBC8BD),
    outline = Color(0xFF89998C), outlineVariant = Color(0xFF3E4D41)
)
private val Type = Typography(
    displayLarge = TextStyle(fontFamily = FontFamily.Serif, fontSize = 44.sp, lineHeight = 49.sp, letterSpacing = (-1).sp),
    headlineLarge = TextStyle(fontFamily = FontFamily.Serif, fontSize = 34.sp, lineHeight = 40.sp, letterSpacing = (-0.5).sp),
    headlineMedium = TextStyle(fontFamily = FontFamily.Serif, fontSize = 28.sp, lineHeight = 34.sp),
    titleLarge = TextStyle(fontFamily = FontFamily.SansSerif, fontSize = 22.sp, lineHeight = 28.sp, fontWeight = FontWeight.Medium),
    bodyLarge = TextStyle(fontFamily = FontFamily.SansSerif, fontSize = 17.sp, lineHeight = 26.sp),
    bodyMedium = TextStyle(fontFamily = FontFamily.SansSerif, fontSize = 15.sp, lineHeight = 22.sp),
    labelLarge = TextStyle(fontFamily = FontFamily.SansSerif, fontSize = 14.sp, lineHeight = 20.sp, fontWeight = FontWeight.Medium)
)
@Composable fun WingmanTheme(content: @Composable () -> Unit) {
    MaterialTheme(colorScheme = if (isSystemInDarkTheme()) Dark else Light, typography = Type, content = content)
}
