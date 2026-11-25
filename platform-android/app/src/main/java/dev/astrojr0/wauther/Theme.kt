package dev.astrojr0.wauther

import androidx.compose.animation.core.CubicBezierEasing
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Typography
import androidx.compose.material3.darkColorScheme
import androidx.compose.runtime.Composable
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.text.font.Font
import androidx.compose.ui.text.font.FontFamily
import androidx.compose.ui.text.style.TextGeometricTransform

private val Scheme = darkColorScheme(
    primary = Color(0xFF9FCAFF),
    onPrimary = Color(0xFF003258),
    primaryContainer = Color(0xFF00497D),
    onPrimaryContainer = Color(0xFFD1E4FF),
    secondaryContainer = Color(0xFF3B4858),
    onSecondaryContainer = Color(0xFFE0E2E8),
    tertiaryContainer = Color(0xFF523F5F),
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

// Dangrek is a static font; the sideways stretch comes from scaleX
val Flex = FontFamily(Font(R.font.dangrek))

private val Stretch = TextGeometricTransform(scaleX = 1.2f)

private val Type = Typography().let {
    it.copy(
        displayLarge = it.displayLarge.copy(fontFamily = Flex, textGeometricTransform = Stretch),
        displayMedium = it.displayMedium.copy(fontFamily = Flex, textGeometricTransform = Stretch),
        displaySmall = it.displaySmall.copy(fontFamily = Flex, textGeometricTransform = Stretch),
        headlineLarge = it.headlineLarge.copy(fontFamily = Flex, textGeometricTransform = Stretch),
        headlineMedium = it.headlineMedium.copy(fontFamily = Flex, textGeometricTransform = Stretch),
        headlineSmall = it.headlineSmall.copy(fontFamily = Flex, textGeometricTransform = Stretch),
        titleLarge = it.titleLarge.copy(fontFamily = Flex, textGeometricTransform = Stretch),
        titleMedium = it.titleMedium.copy(fontFamily = Flex, textGeometricTransform = Stretch),
        titleSmall = it.titleSmall.copy(fontFamily = Flex, textGeometricTransform = Stretch),
        bodyLarge = it.bodyLarge.copy(fontFamily = Flex, textGeometricTransform = Stretch),
        bodyMedium = it.bodyMedium.copy(fontFamily = Flex, textGeometricTransform = Stretch),
        bodySmall = it.bodySmall.copy(fontFamily = Flex, textGeometricTransform = Stretch),
        labelLarge = it.labelLarge.copy(fontFamily = Flex, textGeometricTransform = Stretch),
        labelMedium = it.labelMedium.copy(fontFamily = Flex, textGeometricTransform = Stretch),
        labelSmall = it.labelSmall.copy(fontFamily = Flex, textGeometricTransform = Stretch),
    )
}

@Composable
fun WAutherTheme(content: @Composable () -> Unit) {
    MaterialTheme(colorScheme = Scheme, typography = Type, content = content)
}