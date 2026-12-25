package vn.kotojp.app.widget

import android.content.Context
import android.content.Intent
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp
import androidx.glance.ColorFilter
import androidx.glance.GlanceId
import androidx.glance.GlanceModifier
import androidx.glance.Image
import androidx.glance.ImageProvider
import androidx.glance.action.clickable
import androidx.glance.appwidget.GlanceAppWidget
import androidx.glance.appwidget.GlanceAppWidgetReceiver
import androidx.glance.appwidget.action.actionStartActivity
import androidx.glance.appwidget.provideContent
import androidx.glance.background
import androidx.glance.layout.Alignment
import androidx.glance.layout.Column
import androidx.glance.layout.Row
import androidx.glance.layout.Spacer
import androidx.glance.layout.fillMaxSize
import androidx.glance.layout.height
import androidx.glance.layout.padding
import androidx.glance.layout.size
import androidx.glance.layout.width
import androidx.glance.text.FontWeight
import androidx.glance.text.Text
import androidx.glance.text.TextStyle
import androidx.glance.unit.ColorProvider
import kotlinx.coroutines.CancellationException
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.withContext
import uniffi.kotojp_core.KotoJpCore
import vn.kotojp.app.MainActivity
import vn.kotojp.app.R
import java.io.File

class KotoJpWidget : GlanceAppWidget() {
    override suspend fun provideGlance(context: Context, id: GlanceId) {
        val (dueCount, streak) = withContext(Dispatchers.IO) {
            val newDb = File(context.filesDir, "kotojp.db")
            val legacyDb = File(context.filesDir, "nihongo.db")
            val dbFile = if (newDb.exists()) newDb else legacyDb
            if (!dbFile.exists()) return@withContext 0 to 0

            try {
                System.loadLibrary("kotojp_core")
                KotoJpCore.open(dbFile.absolutePath).use { core ->
                    val stats = core.getDashboardStats()
                    stats.dueCount to stats.streakDays
                }
            } catch (e: CancellationException) {
                throw e
            } catch (_: Exception) {
                0 to 0
            }
        }

        val launchIntent = Intent(context, MainActivity::class.java).apply {
            putExtra("open_tab", "practice")
            flags = Intent.FLAG_ACTIVITY_SINGLE_TOP or Intent.FLAG_ACTIVITY_CLEAR_TOP
        }

        provideContent {
            Column(
                modifier = GlanceModifier
                    .fillMaxSize()
                    .background(ColorProvider(Color(0xFF312E81)))
                    .padding(14.dp)
                    .clickable(actionStartActivity(launchIntent)),
                verticalAlignment = Alignment.CenterVertically
            ) {
                Row(verticalAlignment = Alignment.CenterVertically) {
                    Image(
                        provider = ImageProvider(R.drawable.ic_ui_app_mark),
                        contentDescription = null,
                        modifier = GlanceModifier.size(16.dp),
                        colorFilter = ColorFilter.tint(ColorProvider(Color.White))
                    )
                    Spacer(modifier = GlanceModifier.width(6.dp))
                    Text(
                        text = "KotoJP",
                        style = TextStyle(
                            color = ColorProvider(Color.White),
                            fontSize = 15.sp,
                            fontWeight = FontWeight.Bold
                        )
                    )
                    Spacer(modifier = GlanceModifier.defaultWeight())
                    Text(
                        text = "$streak ngày",
                        style = TextStyle(
                            color = ColorProvider(Color(0xFFFDE68A)), // 10.6:1 contrast on #312E81!
                            fontSize = 12.sp,
                            fontWeight = FontWeight.Bold
                        )
                    )
                }
                Spacer(modifier = GlanceModifier.height(8.dp))
                Text(
                    text = "$dueCount thẻ đến hạn",
                    style = TextStyle(
                        color = ColorProvider(Color.White),
                        fontSize = 20.sp,
                        fontWeight = FontWeight.Bold
                    )
                )
                Text(
                    text = "Chạm để ôn nhanh",
                    style = TextStyle(
                        color = ColorProvider(Color(0xFFEEF2FF)),
                        fontSize = 12.sp
                    )
                )
            }
        }
    }
}

class KotoJpWidgetReceiver : GlanceAppWidgetReceiver() {
    override val glanceAppWidget: GlanceAppWidget = KotoJpWidget()
}
