package vn.kotojp.app.ui.theme

import androidx.compose.foundation.BorderStroke
import androidx.compose.foundation.isSystemInDarkTheme
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.darkColorScheme
import androidx.compose.material3.lightColorScheme
import androidx.compose.runtime.Composable
import androidx.compose.runtime.CompositionLocalProvider
import androidx.compose.runtime.Immutable
import androidx.compose.runtime.staticCompositionLocalOf
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.unit.dp

// Synced 1:1 with shared-design/tokens.json v2.0.0 (WCAG 2.1 AA+/AAA High-Contrast)
val IndigoPrimary = Color(0xFF4338CA)
val IndigoDeep = Color(0xFF312E81)
val IndigoLight = Color(0xFF818CF8)
val IndigoSoft = Color(0xFFDCE4FF)
val IndigoButtonDark = Color(0xFF4F46E5)
val SakuraCoral = Color(0xFFBE123C)
val SakuraCoralSoft = Color(0xFFFB7185)

val FsrsAgain = Color(0xFFDC2626)
val FsrsHard = Color(0xFFB45309)
val FsrsGood = Color(0xFF047857)
val FsrsEasy = Color(0xFF4338CA)

@Immutable
data class KotoSemanticColors(
    val borderStrong: Color,
    val textPrimary: Color,
    val textSecondary: Color,
    val textMuted: Color,
    val primaryButton: Color,
    val againColor: Color,
    val againBg: Color,
    val againFg: Color,
    val hardColor: Color,
    val hardBg: Color,
    val hardFg: Color,
    val goodColor: Color,
    val goodBg: Color,
    val goodFg: Color,
    val easyColor: Color,
    val easyBg: Color,
    val easyFg: Color,
    val n5Bg: Color,
    val n5Fg: Color,
    val n4Bg: Color,
    val n4Fg: Color,
    val heatmap: List<Color>,
    val isDark: Boolean
)

val LightKotoSemantics = KotoSemanticColors(
    borderStrong = Color(0xFF64748B),
    textPrimary = Color(0xFF090E1A),
    textSecondary = Color(0xFF1E293B),
    textMuted = Color(0xFF3F4F66),
    primaryButton = Color(0xFF4338CA),
    againColor = Color(0xFFDC2626),
    againBg = Color(0xFFFEE2E2),
    againFg = Color(0xFF991B1B),
    hardColor = Color(0xFFB45309),
    hardBg = Color(0xFFFEF3C7),
    hardFg = Color(0xFF78350F),
    goodColor = Color(0xFF047857),
    goodBg = Color(0xFFD1FAE5),
    goodFg = Color(0xFF064E3B),
    easyColor = Color(0xFF4338CA),
    easyBg = Color(0xFFDCE4FF),
    easyFg = Color(0xFF1E1B4B),
    n5Bg = Color(0xFFDCFCE7),
    n5Fg = Color(0xFF14532D),
    n4Bg = Color(0xFFE0F2FE),
    n4Fg = Color(0xFF0C4A6E),
    heatmap = listOf(
        Color(0xFFCBD5E1),
        Color(0xFFA5B4FC),
        Color(0xFF6366F1),
        Color(0xFF4338CA),
        Color(0xFF312E81)
    ),
    isDark = false
)

val DarkKotoSemantics = KotoSemanticColors(
    borderStrong = Color(0xFF64748B),
    textPrimary = Color(0xFFFFFFFF),
    textSecondary = Color(0xFFE2E8F0),
    textMuted = Color(0xFFCBD5E1),
    primaryButton = IndigoButtonDark,
    againColor = Color(0xFFF87171),
    againBg = Color(0xFF5C1414),
    againFg = Color(0xFFFECACA),
    hardColor = Color(0xFFFBBF24),
    hardBg = Color(0xFF5C320A),
    hardFg = Color(0xFFFDE68A),
    goodColor = Color(0xFF34D399),
    goodBg = Color(0xFF064E3B),
    goodFg = Color(0xFFA7F3D0),
    easyColor = Color(0xFF818CF8),
    easyBg = Color(0xFF2E2A72),
    easyFg = Color(0xFFE0E7FF),
    n5Bg = Color(0xFF0D4A2E),
    n5Fg = Color(0xFFBBF7D0),
    n4Bg = Color(0xFF0A3E5E),
    n4Fg = Color(0xFFBAE6FD),
    heatmap = listOf(
        Color(0xFF1E293B),
        Color(0xFF312E81),
        Color(0xFF4F46E5),
        Color(0xFF818CF8),
        Color(0xFFC7D2FE)
    ),
    isDark = true
)

val LocalKotoColors = staticCompositionLocalOf { LightKotoSemantics }

private val LightColors = lightColorScheme(
    primary = IndigoPrimary,
    onPrimary = Color.White,
    primaryContainer = IndigoSoft,
    onPrimaryContainer = Color(0xFF1E1B4B),
    secondary = SakuraCoral,
    onSecondary = Color.White,
    secondaryContainer = Color(0xFFFFE4E6),
    onSecondaryContainer = Color(0xFF881337),
    background = Color(0xFFEEF2F7),
    onBackground = Color(0xFF090E1A),
    surface = Color.White,
    onSurface = Color(0xFF090E1A),
    surfaceVariant = Color(0xFFE2E8F0),
    onSurfaceVariant = Color(0xFF1E293B),
    outline = Color(0xFF64748B),
    outlineVariant = Color(0xFF94A3B8)
)

private val DarkColors = darkColorScheme(
    primary = IndigoLight,
    onPrimary = Color.White,
    primaryContainer = Color(0xFF2E2A72),
    onPrimaryContainer = Color(0xFFEEF2FF),
    secondary = SakuraCoralSoft,
    onSecondary = Color.White,
    secondaryContainer = Color(0xFF6B122B),
    onSecondaryContainer = Color(0xFFFFE4E6),
    background = Color(0xFF060A14),
    onBackground = Color.White,
    surface = Color(0xFF111827),
    onSurface = Color.White,
    surfaceVariant = Color(0xFF1B2538),
    onSurfaceVariant = Color(0xFFE2E8F0),
    outline = Color(0xFF64748B),
    outlineVariant = Color(0xFF334155)
)

@Composable
fun kotoCardBorder(): BorderStroke =
    BorderStroke(1.dp, LocalKotoColors.current.borderStrong)

@Composable
fun KotoTheme(
    darkTheme: Boolean = isSystemInDarkTheme(),
    content: @Composable () -> Unit
) {
    val semantics = if (darkTheme) DarkKotoSemantics else LightKotoSemantics
    CompositionLocalProvider(LocalKotoColors provides semantics) {
        MaterialTheme(
            colorScheme = if (darkTheme) DarkColors else LightColors,
            content = content
        )
    }
}
