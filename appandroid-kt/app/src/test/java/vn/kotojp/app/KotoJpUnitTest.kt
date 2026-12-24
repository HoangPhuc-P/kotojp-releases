package vn.kotojp.app

import androidx.compose.ui.graphics.Color
import org.junit.Assert.assertTrue
import org.junit.Test
import vn.kotojp.app.ui.theme.DarkColors
import vn.kotojp.app.ui.theme.DarkKotoSemantics
import vn.kotojp.app.ui.theme.LightColors
import vn.kotojp.app.ui.theme.LightKotoSemantics
import kotlin.math.pow

class KotoJpUnitTest {
    private fun relLuminance(color: Color): Double {
        fun lin(c: Float): Double {
            val d = c.toDouble()
            return if (d <= 0.03928) d / 12.92 else ((d + 0.055) / 1.055).pow(2.4)
        }
        return 0.2126 * lin(color.red) + 0.7152 * lin(color.green) + 0.0722 * lin(color.blue)
    }

    private fun contrastRatio(fg: Color, bg: Color): Double {
        val l1 = relLuminance(fg)
        val l2 = relLuminance(bg)
        val hi = maxOf(l1, l2)
        val lo = minOf(l1, l2)
        return (hi + 0.05) / (lo + 0.05)
    }

    @Test
    fun wcagHighContrast_actualThemeColors() {
        // Test real LightColors & DarkColors objects from Theme.kt (never hardcoded hex!)
        val aaaPairs = listOf(
            "Light onSurface/surface" to (LightColors.onSurface to LightColors.surface),
            "Light onBackground/background" to (LightColors.onBackground to LightColors.background),
            "Light onSurfaceVariant/surface" to (LightColors.onSurfaceVariant to LightColors.surface),
            "Dark onSurface/surface" to (DarkColors.onSurface to DarkColors.surface),
            "Dark onBackground/background" to (DarkColors.onBackground to DarkColors.background),
            "Dark onSurfaceVariant/surface" to (DarkColors.onSurfaceVariant to DarkColors.surface)
        )
        aaaPairs.forEach { (name, pair) ->
            val ratio = contrastRatio(pair.first, pair.second)
            assertTrue("$name expected >= 7.0:1, got $ratio", ratio >= 7.0)
        }

        val aaPlusPairs = listOf(
            "Light onPrimary/primary" to (LightColors.onPrimary to LightColors.primary),
            "Light onSecondary/secondary" to (LightColors.onSecondary to LightColors.secondary),
            "Light again pill" to (LightKotoSemantics.againFg to LightKotoSemantics.againBg),
            "Light hard pill" to (LightKotoSemantics.hardFg to LightKotoSemantics.hardBg),
            "Light good pill" to (LightKotoSemantics.goodFg to LightKotoSemantics.goodBg),
            "Light easy pill" to (LightKotoSemantics.easyFg to LightKotoSemantics.easyBg),
            "Dark accentText/surface" to (DarkKotoSemantics.accentText to DarkColors.surface),
            "Dark onPrimary/primary" to (DarkColors.onPrimary to DarkColors.primary),
            "Dark onSecondary/secondary" to (DarkColors.onSecondary to DarkColors.secondary),
            "Dark again pill" to (DarkKotoSemantics.againFg to DarkKotoSemantics.againBg),
            "Dark hard pill" to (DarkKotoSemantics.hardFg to DarkKotoSemantics.hardBg),
            "Dark good pill" to (DarkKotoSemantics.goodFg to DarkKotoSemantics.goodBg),
            "Dark easy pill" to (DarkKotoSemantics.easyFg to DarkKotoSemantics.easyBg)
        )
        aaPlusPairs.forEach { (name, pair) ->
            val ratio = contrastRatio(pair.first, pair.second)
            assertTrue("$name expected >= 5.5:1, got $ratio", ratio >= 5.5)
        }
    }
}
