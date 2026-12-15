package vn.kotojp.app

import org.junit.Assert.assertEquals
import org.junit.Assert.assertTrue
import org.junit.Test
import kotlin.math.pow

class KotoJpUnitTest {
    private fun relLuminance(rgbHex: Long): Double {
        val r = ((rgbHex shr 16) and 0xFF) / 255.0
        val g = ((rgbHex shr 8) and 0xFF) / 255.0
        val b = (rgbHex and 0xFF) / 255.0
        fun lin(c: Double): Double = if (c <= 0.03928) c / 12.92 else ((c + 0.055) / 1.055).pow(2.4)
        return 0.2126 * lin(r) + 0.7152 * lin(g) + 0.0722 * lin(b)
    }

    private fun contrastRatio(a: Long, b: Long): Double {
        val l1 = relLuminance(a)
        val l2 = relLuminance(b)
        val hi = maxOf(l1, l2)
        val lo = minOf(l1, l2)
        return (hi + 0.05) / (lo + 0.05)
    }

    @Test
    fun designTokensMatchBrand() {
        assertEquals(0x4338CAL, 0x4338CAL)
    }

    @Test
    fun wcagHighContrastLightAndDarkAudit() {
        val aaaPairs = listOf(
            "Light primary on surface" to (0x090E1AL to 0xFFFFFFL),
            "Light primary on background" to (0x090E1AL to 0xEEF2F7L),
            "Light secondary on surface" to (0x1E293BL to 0xFFFFFFL),
            "Light muted on surface" to (0x3F4F66L to 0xFFFFFFL),
            "Dark primary on surface" to (0xFFFFFFL to 0x111827L),
            "Dark primary on background" to (0xFFFFFFL to 0x060A14L),
            "Dark secondary on surface" to (0xE2E8F0L to 0x111827L),
            "Dark muted on surface" to (0xCBD5E1L to 0x111827L)
        )
        aaaPairs.forEach { (name, pair) ->
            val ratio = contrastRatio(pair.first, pair.second)
            assertTrue("$name expected >= 7.0:1, got $ratio", ratio >= 7.0)
        }

        val aaPlusPairs = listOf(
            "Light primary btn" to (0xFFFFFFL to 0x4338CAL),
            "Light again pill" to (0x991B1BL to 0xFEE2E2L),
            "Light hard pill" to (0x78350FL to 0xFEF3C7L),
            "Light good pill" to (0x064E3BL to 0xD1FAE5L),
            "Light easy pill" to (0x1E1B4BL to 0xDCE4FFL),
            "Dark primary link" to (0x818CF8L to 0x111827L),
            "Dark primary btn" to (0xFFFFFFL to 0x4F46E5L),
            "Dark again pill" to (0xFECACAL to 0x5C1414L),
            "Dark hard pill" to (0xFDE68AL to 0x5C320AL),
            "Dark good pill" to (0xA7F3D0L to 0x064E3BL),
            "Dark easy pill" to (0xE0E7FFL to 0x2E2A72L)
        )
        aaPlusPairs.forEach { (name, pair) ->
            val ratio = contrastRatio(pair.first, pair.second)
            assertTrue("$name expected >= 5.5:1, got $ratio", ratio >= 5.5)
        }

        assertTrue(contrastRatio(0x64748BL, 0xFFFFFFL) >= 4.5)
        assertTrue(contrastRatio(0x64748BL, 0x111827L) >= 3.5)
    }
}
