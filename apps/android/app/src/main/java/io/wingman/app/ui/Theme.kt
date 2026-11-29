package io.wingman.app.ui

import androidx.compose.foundation.isSystemInDarkTheme
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.ButtonDefaults
import androidx.compose.material3.Shapes
import androidx.compose.material3.Typography
import androidx.compose.material3.darkColorScheme
import androidx.compose.material3.lightColorScheme
import androidx.compose.runtime.Composable
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.text.TextStyle
import androidx.compose.ui.text.font.Font
import androidx.compose.ui.text.font.FontFamily
import io.wingman.app.R
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.unit.sp
import androidx.compose.ui.unit.dp

internal val ElectricViolet = Color(0xFF7B4DFF)
private val Light = lightColorScheme(
    primary = Color(0xFF6840E6), onPrimary = Color(0xFFFFFFFF),
    primaryContainer = Color(0xFFE8E1FF), onPrimaryContainer = Color(0xFF251663),
    secondary = Color(0xFF535469), onSecondary = Color(0xFFFFFFFF),
    secondaryContainer = Color(0xFFE9E7F5), onSecondaryContainer = Color(0xFF161824),
    tertiary = Color(0xFF535469), onTertiary = Color(0xFFFFFFFF),
    tertiaryContainer = Color(0xFFE9E7F5), onTertiaryContainer = Color(0xFF161824),
    background = Color(0xFFE6E3F0), onBackground = Color(0xFF17151F),
    surface = Color(0xFFE6E3F0), onSurface = Color(0xFF17151F),
    surfaceContainer = Color(0xFFE9E9EE), surfaceContainerLow = Color(0xFFFCFCFD),
    surfaceContainerHigh = Color(0xFFE3E3EA), surfaceContainerHighest = Color(0xFFDCDCE4),
    surfaceVariant = Color(0xFFE3E3EA), onSurfaceVariant = Color(0xFF51515F),
    inverseSurface = Color(0xFF17151F), inverseOnSurface = Color(0xFFE6E3F0),
    outline = Color(0xFF747388), outlineVariant = Color(0xFFD5D2E4)
)
private val Dark = darkColorScheme(
    primary = Color(0xFFC6B9FF), onPrimary = Color(0xFF261362),
    primaryContainer = Color(0xFF342861), onPrimaryContainer = Color(0xFFEAE2FF),
    secondary = Color(0xFFBCBDD1), onSecondary = Color(0xFF161824),
    secondaryContainer = Color(0xFF292C3D), onSecondaryContainer = Color(0xFFF7F7FF),
    tertiary = Color(0xFFBCBDD1), onTertiary = Color(0xFF161824),
    tertiaryContainer = Color(0xFF292C3D), onTertiaryContainer = Color(0xFFF7F7FF),
    background = Color(0xFF17151F), onBackground = Color(0xFFE6E3F0),
    surface = Color(0xFF17151F), onSurface = Color(0xFFE6E3F0),
    surfaceContainer = Color(0xFF212129), surfaceContainerLow = Color(0xFF1B1B23),
    surfaceContainerHigh = Color(0xFF292932), surfaceContainerHighest = Color(0xFF33333D),
    inverseSurface = Color(0xFFE6E3F0), inverseOnSurface = Color(0xFF17151F),
    surfaceVariant = Color(0xFF292C3D), onSurfaceVariant = Color(0xFFBCBDD1),
    outline = Color(0xFF9194AC), outlineVariant = Color(0xFF3A3D52)
)
private val Poppins = FontFamily(
    Font(R.font.poppins_regular, FontWeight.Normal),
    Font(R.font.poppins_medium, FontWeight.Medium),
    Font(R.font.poppins_semibold, FontWeight.SemiBold)
)
private val DefaultType = Typography()
private val Type = Typography(
    displayMedium = DefaultType.displayMedium.copy(fontFamily = Poppins),
    displaySmall = DefaultType.displaySmall.copy(fontFamily = Poppins),
    headlineSmall = DefaultType.headlineSmall.copy(fontFamily = Poppins),
    titleSmall = DefaultType.titleSmall.copy(fontFamily = Poppins),
    bodySmall = DefaultType.bodySmall.copy(fontFamily = Poppins),
    labelMedium = DefaultType.labelMedium.copy(fontFamily = Poppins),
    displayLarge = TextStyle(fontFamily = Poppins, fontWeight = FontWeight.SemiBold, fontSize = 46.sp, lineHeight = 48.sp, letterSpacing = (-2.2).sp),
    headlineLarge = TextStyle(fontFamily = Poppins, fontWeight = FontWeight.SemiBold, fontSize = 34.sp, lineHeight = 38.sp, letterSpacing = (-1.1).sp),
    headlineMedium = TextStyle(fontFamily = Poppins, fontWeight = FontWeight.SemiBold, fontSize = 27.sp, lineHeight = 33.sp, letterSpacing = (-0.6).sp),
    titleMedium = TextStyle(fontFamily = Poppins, fontWeight = FontWeight.SemiBold, fontSize = 17.sp, lineHeight = 23.sp),
    labelSmall = TextStyle(fontFamily = Poppins, fontSize = 11.sp, lineHeight = 16.sp, letterSpacing = 0.45.sp),
    titleLarge = TextStyle(fontFamily = Poppins, fontSize = 22.sp, lineHeight = 28.sp, fontWeight = FontWeight.Medium),
    bodyLarge = TextStyle(fontFamily = Poppins, fontSize = 17.sp, lineHeight = 26.sp),
    bodyMedium = TextStyle(fontFamily = Poppins, fontSize = 15.sp, lineHeight = 22.sp),
    labelLarge = TextStyle(fontFamily = Poppins, fontSize = 14.sp, lineHeight = 20.sp, fontWeight = FontWeight.Medium)
)
private val Form = Shapes(
    extraSmall = RoundedCornerShape(6.dp), small = RoundedCornerShape(8.dp),
    medium = RoundedCornerShape(12.dp), large = RoundedCornerShape(16.dp),
    extraLarge = RoundedCornerShape(24.dp)
)
@Composable internal fun WingActionColors() =
    ButtonDefaults.buttonColors(containerColor = ElectricViolet, contentColor = Color.White)

@Composable fun WingmanTheme(content: @Composable () -> Unit) {
    MaterialTheme(colorScheme = if (isSystemInDarkTheme()) Dark else Light, typography = Type, shapes = Form, content = content)
}
