package dev.astrojr0.wauther

import androidx.compose.animation.core.CubicBezierEasing
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Typography
import androidx.compose.material3.darkColorScheme
import androidx.compose.runtime.Composable
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.text.font.Font
import androidx.compose.ui.text.font.FontFamily
import androidx.compose.ui.text.font.FontWeight

private val Scheme = darkColorScheme(
    primary = Color(0xFF9FCAFF),
    onPrimary = Color(0xFF003258),
    primaryContainer = Color(0xFF00497D),
    onPrimaryContainer = Color(0xFFD1E4FF),
    error = Color(0xFFFFB4AB),
    onError = Color(0xFF690005),
    surface = Color(0xFF101418),
    onSurface = Color(0xFFE0E2E8),
    onSurfaceVariant = Color(0xFFC3C7CF),
    outline = Color(0xFF8D9199),
    outlineVariant = Color(0xFF43474E),
    inverseSurface = Color(0xFFE0E2E8),
    inverseOnSurface = Color(0xFF2E3135),
    inversePrimary = Color(0xFF0061A4),
    surfaceContainer = Color(0xFF1D2024),
    surfaceContainerHigh = Color(0xFF272A2F),
    surfaceContainerHighest = Color(0xFF32353A),
)

// M3's emphasized easing; every morph in the app takes MorphMs
val Emphasized = CubicBezierEasing(0.2f, 0f, 0f, 1f)
const val MorphMs = 340

// one variable font, used at the light cut for key names and the bold cut for codes
val Brand = FontFamily(
    Font(R.font.nunito, FontWeight.Light),
    Font(R.font.nunito, FontWeight.Normal),
    Font(R.font.nunito, FontWeight.Bold),
)

private val Type = Typography().let {
    it.copy(
        displayLarge = it.displayLarge.copy(fontFamily = Brand),
        displayMedium = it.displayMedium.copy(fontFamily = Brand),
        displaySmall = it.displaySmall.copy(fontFamily = Brand),
        headlineLarge = it.headlineLarge.copy(fontFamily = Brand),
        headlineMedium = it.headlineMedium.copy(fontFamily = Brand),
        headlineSmall = it.headlineSmall.copy(fontFamily = Brand),
        titleLarge = it.titleLarge.copy(fontFamily = Brand),
        titleMedium = it.titleMedium.copy(fontFamily = Brand),
        titleSmall = it.titleSmall.copy(fontFamily = Brand),
        bodyLarge = it.bodyLarge.copy(fontFamily = Brand),
        bodyMedium = it.bodyMedium.copy(fontFamily = Brand),
        bodySmall = it.bodySmall.copy(fontFamily = Brand),
        labelLarge = it.labelLarge.copy(fontFamily = Brand),
        labelMedium = it.labelMedium.copy(fontFamily = Brand),
        labelSmall = it.labelSmall.copy(fontFamily = Brand),
    )
}

@Composable
fun WAutherTheme(content: @Composable () -> Unit) {
    MaterialTheme(colorScheme = Scheme, typography = Type, content = content)
}