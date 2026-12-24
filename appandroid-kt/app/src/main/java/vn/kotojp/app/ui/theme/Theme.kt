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

// Synced 1:1 with shared-design/tokens.json v3.0.0 (WCAG 2.1 AA+/AAA Zen-Clean)
val IndigoPrimary = Color(0xFF4338CA)
val IndigoDeep = Color(0xFF312E81)
val IndigoLight = Color(0xFF818CF8)
val IndigoSoft = Color(0xFFDCE4FF)
val IndigoButtonDark = Color(0xFF4F46E5)
val SakuraCoral = Color(0xFFBE123C)

@Immutable
data class KotoSemanticColors(
    val border: Color,
    val borderStrong: Color,
    val accentText: Color,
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
    val heatmap0: Color,
    val heatmap1: Color,
    val heatmap2: Color,
    val heatmap3: Color,
    val heatmap4: Color,
) {
    fun heatmapColor(count: Int): Color = when {
        count <= 0 -> heatmap0
        count < 5 -> heatmap1
        count < 15 -> heatmap2
        count < 30 -> heatmap3
        else -> heatmap4
    }
}

val LightKotoSemantics = KotoSemanticColors(
    border = Color(0xFFCBD5E1),
    borderStrong = Color(0xFF64748B),
    accentText = Color(0xFF4338CA),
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
    heatmap0 = Color(0xFFCBD5E1),
    heatmap1 = Color(0xFFA5B4FC),
    heatmap2 = Color(0xFF6366F1),
    heatmap3 = Color(0xFF4338CA),
    heatmap4 = Color(0xFF312E81)
)

val DarkKotoSemantics = KotoSemanticColors(
    border = Color(0xFF243044),
    borderStrong = Color(0xFF64748B),
    accentText = IndigoLight,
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
    heatmap0 = Color(0xFF1E293B),
    heatmap1 = Color(0xFF312E81),
    heatmap2 = Color(0xFF4F46E5),
    heatmap3 = Color(0xFF818CF8),
    heatmap4 = Color(0xFFC7D2FE)
)

val LocalKotoColors = staticCompositionLocalOf { LightKotoSemantics }

internal val LightColors = lightColorScheme(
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
    outlineVariant = Color(0xFFCBD5E1)
)

// Fixed Dark Mode contrast: primary=#4F46E5 w/ onPrimary=White (6.29:1 AA+), secondary=#BE123C w/ White (6.44:1 AA+)!
internal val DarkColors = darkColorScheme(
    primary = IndigoButtonDark,
    onPrimary = Color.White,
    primaryContainer = Color(0xFF2E2A72),
    onPrimaryContainer = Color(0xFFEEF2FF),
    secondary = SakuraCoral,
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
    outlineVariant = Color(0xFF243044)
)

@Composable
fun kotoCardBorder(): BorderStroke =
    BorderStroke(1.dp, LocalKotoColors.current.border)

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
