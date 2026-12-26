package vn.kotojp.app

import androidx.compose.ui.graphics.Color
import org.json.JSONArray
import org.junit.Assert.assertEquals
import org.junit.Assert.assertTrue
import org.junit.Test
import java.io.File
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

    @Test
    fun iconsAndDataset_areSynchronizedAndComplete() {
        val drawableDir = File("src/main/res/drawable")
        val requiredIcons = listOf(
            "home", "search", "layers", "book", "bar_chart", "speaker", "speaker_slow",
            "star", "star_filled", "shuffle", "sync", "sun", "moon", "check", "flame",
            "chevron_right", "chevron_down", "close", "play", "download", "upload",
            "sparkles", "target", "undo", "quiz", "app_mark",
            "qr_code", "keyboard", "history", "plus", "edit", "kanji"
        )
        requiredIcons.forEach { name ->
            val f = File(drawableDir, "ic_ui_$name.xml")
            assertTrue("Missing Android vector icon: ${f.path}", f.isFile && f.length() > 80)
        }
        val brandBadge = File(drawableDir, "ic_brand_badge.xml")
        assertTrue("Missing full-color brand badge: ${brandBadge.path}", brandBadge.isFile && brandBadge.length() > 200)

        assertTrue("Missing dict_core.json.gz", File("../../data/dict_core.json.gz").isFile)
        assertTrue("Missing kanji_joyo.json.gz", File("../../data/kanji_joyo.json.gz").isFile)

        // Private LAN IP validation check for QR Sync
        assertTrue(vn.kotojp.app.sync.LanSyncClient.isPrivateIpv4("192.168.1.20"))
        assertTrue(vn.kotojp.app.sync.LanSyncClient.isPrivateIpv4("10.0.0.5"))
        assertTrue(vn.kotojp.app.sync.LanSyncClient.isPrivateIpv4("172.16.4.2"))
        assertTrue(!vn.kotojp.app.sync.LanSyncClient.isPrivateIpv4("8.8.8.8"))
        assertTrue(!vn.kotojp.app.sync.LanSyncClient.isPrivateIpv4("127.0.0.1"))
        assertTrue(!vn.kotojp.app.sync.LanSyncClient.isPrivateIpv4("169.254.1.1"))

        val vocabFile = File("../../data/vocab_data.json")
        assertTrue("Missing shared vocab_data.json at ${vocabFile.absolutePath}", vocabFile.isFile)
        val arr = JSONArray(vocabFile.readText(Charsets.UTF_8))
        assertEquals(807, arr.length())

        val lessons = mutableSetOf<Int>()
        val titlesByLesson = mutableMapOf<Int, String>()
        val kanjis = mutableSetOf<String>()
        for (i in 0 until arr.length()) {
            val obj = arr.getJSONObject(i)
            val lesson = obj.getInt("lesson")
            val title = obj.getString("lessonTitle")
            val kanji = obj.getString("kanji")
            assertEquals("N3", obj.getString("level"))
            assertTrue("Duplicate kanji: $kanji", kanjis.add(kanji))
            assertTrue("Title must not start with 'Bài ': $title", !title.startsWith("Bài "))
            assertTrue("Empty exampleJp for ${obj.getString("id")}", obj.getString("exampleJp").isNotBlank())
            assertTrue("Empty exampleVi for ${obj.getString("id")}", obj.getString("exampleVi").isNotBlank())
            assertTrue("Empty note for ${obj.getString("id")}", obj.getString("note").isNotBlank())
            lessons.add(lesson)
            val prev = titlesByLesson.putIfAbsent(lesson, title)
            if (prev != null) {
                assertEquals("Conflicting title in lesson $lesson", prev, title)
            }
        }
        assertEquals((1..20).toSet(), lessons)
    }
}
