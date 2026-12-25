package vn.kotojp.app.ui.screens

import androidx.compose.foundation.background
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.IntrinsicSize
import androidx.compose.foundation.layout.PaddingValues
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.fillMaxHeight
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.heightIn
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.layout.width
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.foundation.verticalScroll
import androidx.compose.material3.Button
import androidx.compose.material3.ButtonDefaults
import androidx.compose.material3.Card
import androidx.compose.material3.CardDefaults
import androidx.compose.material3.Icon
import androidx.compose.material3.LinearProgressIndicator
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.OutlinedButton
import androidx.compose.material3.Surface
import androidx.compose.material3.Text
import androidx.compose.material3.TextButton
import androidx.compose.runtime.Composable
import androidx.compose.runtime.remember
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.graphics.Brush
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.res.painterResource
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.text.style.TextOverflow
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp
import vn.kotojp.app.R
import vn.kotojp.app.UiState
import vn.kotojp.app.ui.theme.IndigoButtonDark
import vn.kotojp.app.ui.theme.IndigoDeep
import vn.kotojp.app.ui.theme.LocalKotoColors
import vn.kotojp.app.ui.theme.kotoCardBorder
import java.util.Locale

private val GOAL_PRESETS = listOf(10 to "10 thẻ", 20 to "20 (Khuyên)", 30 to "30 thẻ")

@Composable
fun HomeScreen(
    state: UiState,
    onSetDailyGoal: (Int) -> Unit,
    onStartQuickReview: () -> Unit,
    onPracticeLeeches: () -> Unit,
    onStudyLesson: (Int) -> Unit,
    modifier: Modifier = Modifier
) {
    val stats = state.stats ?: return
    val dailyGoal = state.dailyGoal.coerceAtLeast(1)
    val goalProgress = (stats.reviewedToday.toFloat() / dailyGoal).coerceIn(0f, 1f)
    val kotoColors = LocalKotoColors.current

    val suggestedLessons = remember(state.lessons) {
        state.lessons.sortedWith(
            compareByDescending<uniffi.kotojp_core.LessonSummary> { it.due }
                .thenByDescending { it.mastered < it.total }
                .thenByDescending { it.mastered }
                .thenBy { it.lesson }
        ).take(3)
    }

    Column(
        modifier = modifier
            .fillMaxSize()
            .verticalScroll(rememberScrollState())
            .padding(horizontal = 16.dp, vertical = 10.dp),
        verticalArrangement = Arrangement.spacedBy(14.dp)
    ) {
        if (!state.onboardingDone) {
            Card(
                colors = CardDefaults.cardColors(containerColor = MaterialTheme.colorScheme.primaryContainer),
                shape = RoundedCornerShape(16.dp)
            ) {
                Column(modifier = Modifier.padding(14.dp), verticalArrangement = Arrangement.spacedBy(8.dp)) {
                    Row(
                        modifier = Modifier.fillMaxWidth(),
                        horizontalArrangement = Arrangement.SpaceBetween,
                        verticalAlignment = Alignment.CenterVertically
                    ) {
                        Text(
                            "Chào mừng bạn đến với KotoJP!",
                            fontWeight = FontWeight.Bold,
                            fontSize = 15.sp,
                            color = MaterialTheme.colorScheme.onPrimaryContainer
                        )
                        TextButton(onClick = { onSetDailyGoal(state.dailyGoal) }) {
                            Text("Để sau", fontSize = 12.sp)
                        }
                    }
                    Text(
                        "Chọn nhịp học mỗi ngày (có thể đổi lại trong Thống kê):",
                        fontSize = 12.5.sp,
                        color = MaterialTheme.colorScheme.onPrimaryContainer
                    )
                    Row(modifier = Modifier.fillMaxWidth(), horizontalArrangement = Arrangement.spacedBy(6.dp)) {
                        GOAL_PRESETS.forEach { (g, lbl) ->
                            val isRec = g == 20
                            val iconRes = when (g) {
                                10 -> R.drawable.ic_ui_target
                                20 -> R.drawable.ic_ui_flame
                                else -> R.drawable.ic_ui_sparkles
                            }
                            if (isRec) {
                                Button(
                                    onClick = { onSetDailyGoal(g) },
                                    modifier = Modifier.weight(1f).heightIn(min = 48.dp),
                                    contentPadding = PaddingValues(horizontal = 4.dp),
                                    shape = RoundedCornerShape(10.dp)
                                ) {
                                    Icon(painterResource(iconRes), contentDescription = null, modifier = Modifier.size(13.dp))
                                    Spacer(Modifier.width(3.dp))
                                    Text(lbl, fontSize = 11.sp, maxLines = 1, softWrap = false)
                                }
                            } else {
                                OutlinedButton(
                                    onClick = { onSetDailyGoal(g) },
                                    modifier = Modifier.weight(1f).heightIn(min = 48.dp),
                                    contentPadding = PaddingValues(horizontal = 4.dp),
                                    shape = RoundedCornerShape(10.dp)
                                ) {
                                    Icon(painterResource(iconRes), contentDescription = null, modifier = Modifier.size(13.dp))
                                    Spacer(Modifier.width(3.dp))
                                    Text(lbl, fontSize = 11.sp, maxLines = 1, softWrap = false)
                                }
                            }
                        }
                    }
                }
            }
        }

        // Single Zen-Clean Hero Card with 1 primary CTA
        Box(
            modifier = Modifier
                .fillMaxWidth()
                .clip(RoundedCornerShape(22.dp))
                .background(Brush.linearGradient(listOf(IndigoDeep, IndigoButtonDark)))
                .padding(20.dp)
        ) {
            Column(verticalArrangement = Arrangement.spacedBy(12.dp)) {
                Text(
                    text = if (stats.dueCount > 0) "Còn ${stats.dueCount} thẻ đến giờ ôn"
                    else "Hoàn thành mục tiêu hôm nay!",
                    color = Color.White,
                    fontSize = 21.sp,
                    fontWeight = FontWeight.ExtraBold,
                    lineHeight = 27.sp
                )
                Text(
                    text = if (stats.dueCount > 0) "Ôn lại đúng lúc sắp quên giúp bạn nhớ từ vựng lâu và tự nhiên hơn."
                    else "Bạn có thể học thêm từ mới hoặc ôn lại các bài đã học.",
                    color = Color(0xFFEEF2FF),
                    fontSize = 13.sp
                )
                Column(verticalArrangement = Arrangement.spacedBy(4.dp)) {
                    Row(
                        modifier = Modifier.fillMaxWidth(),
                        horizontalArrangement = Arrangement.SpaceBetween
                    ) {
                        Text("Mục tiêu hôm nay", color = Color.White, fontSize = 12.sp)
                        Text(
                            "${stats.reviewedToday}/$dailyGoal thẻ",
                            color = Color.White,
                            fontSize = 12.sp,
                            fontWeight = FontWeight.Bold
                        )
                    }
                    LinearProgressIndicator(
                        progress = { goalProgress },
                        modifier = Modifier
                            .fillMaxWidth()
                            .height(7.dp)
                            .clip(RoundedCornerShape(999.dp)),
                        color = Color.White,
                        trackColor = Color.White.copy(alpha = 0.28f)
                    )
                }

                Button(
                    onClick = onStartQuickReview,
                    modifier = Modifier
                        .fillMaxWidth()
                        .heightIn(min = 48.dp),
                    colors = ButtonDefaults.buttonColors(
                        containerColor = Color.White,
                        contentColor = IndigoDeep
                    ),
                    shape = RoundedCornerShape(12.dp)
                ) {
                    Icon(
                        painterResource(R.drawable.ic_ui_play),
                        contentDescription = null,
                        modifier = Modifier.size(18.dp)
                    )
                    Spacer(Modifier.width(8.dp))
                    Text(
                        if (stats.dueCount > 0) "Ôn ngay" else "Học thêm",
                        fontWeight = FontWeight.Bold,
                        fontSize = 15.sp,
                        maxLines = 1,
                        softWrap = false
                    )
                }
            }
        }

        // 3 Clean KPI Cards (removed duplicated "Cần ôn" card & moved Heatmap exclusively to Stats)
        Row(
            modifier = Modifier
                .fillMaxWidth()
                .height(IntrinsicSize.Max),
            horizontalArrangement = Arrangement.spacedBy(8.dp)
        ) {
            StatMiniCard(
                title = "Chuỗi học",
                value = "${stats.streakDays} ngày",
                sub = "Hôm nay: ${stats.reviewedToday}",
                modifier = Modifier.weight(1f).fillMaxHeight()
            )
            StatMiniCard(
                title = "Đã thuộc",
                value = "${stats.masteredCount}/${stats.totalVocab}",
                sub = "${stats.newCount} từ mới",
                modifier = Modifier.weight(1f).fillMaxHeight()
            )
            StatMiniCard(
                title = "Tỉ lệ nhớ",
                value = if (stats.retentionRate > 0.0) String.format(Locale.US, "%.0f%%", stats.retentionRate) else "—",
                sub = if (stats.retentionRate > 0.0) "Dựa trên lượt ôn" else "Chưa ôn",
                modifier = Modifier.weight(1f).fillMaxHeight()
            )
        }

        // Compact Leech Nudge Banner (only shown when leechCount > 0)
        if (stats.leechCount > 0) {
            Surface(
                shape = RoundedCornerShape(14.dp),
                color = MaterialTheme.colorScheme.secondaryContainer,
                modifier = Modifier.fillMaxWidth()
            ) {
                Row(
                    modifier = Modifier.padding(horizontal = 14.dp, vertical = 10.dp),
                    verticalAlignment = Alignment.CenterVertically,
                    horizontalArrangement = Arrangement.SpaceBetween
                ) {
                    Row(
                        verticalAlignment = Alignment.CenterVertically,
                        horizontalArrangement = Arrangement.spacedBy(8.dp),
                        modifier = Modifier.weight(1f).padding(end = 8.dp)
                    ) {
                        Icon(
                            painterResource(R.drawable.ic_ui_sparkles),
                            contentDescription = null,
                            tint = MaterialTheme.colorScheme.onSecondaryContainer,
                            modifier = Modifier.size(16.dp)
                        )
                        Text(
                            "Bạn có ${stats.leechCount} từ hay quên — ôn lại ngay!",
                            fontSize = 12.5.sp,
                            fontWeight = FontWeight.SemiBold,
                            color = MaterialTheme.colorScheme.onSecondaryContainer
                        )
                    }
                    TextButton(
                        onClick = onPracticeLeeches,
                        modifier = Modifier.heightIn(min = 48.dp)
                    ) {
                        Text(
                            "Ôn ngay",
                            fontWeight = FontWeight.Bold,
                            color = MaterialTheme.colorScheme.onSecondaryContainer
                        )
                    }
                }
            }
        }

        // 3 Smart Suggested Lessons
        if (suggestedLessons.isNotEmpty()) {
            Text(
                "Bài học đề xuất",
                fontWeight = FontWeight.Bold,
                fontSize = 15.5.sp,
                color = MaterialTheme.colorScheme.onBackground
            )
            suggestedLessons.forEach { l ->
                val pct = if (l.total > 0) l.mastered.toFloat() / l.total.toFloat() else 0f
                Card(
                    colors = CardDefaults.cardColors(containerColor = MaterialTheme.colorScheme.surface),
                    border = kotoCardBorder(),
                    shape = RoundedCornerShape(16.dp),
                    modifier = Modifier.fillMaxWidth()
                ) {
                    Row(
                        modifier = Modifier.padding(14.dp),
                        verticalAlignment = Alignment.CenterVertically,
                        horizontalArrangement = Arrangement.spacedBy(12.dp)
                    ) {
                        Column(modifier = Modifier.weight(1f), verticalArrangement = Arrangement.spacedBy(4.dp)) {
                            Text(
                                "Bài ${l.lesson} · ${l.mastered}/${l.total} thuộc",
                                fontSize = 11.5.sp,
                                fontWeight = FontWeight.Bold,
                                color = kotoColors.accentText
                            )
                            Text(
                                l.title,
                                fontWeight = FontWeight.SemiBold,
                                fontSize = 14.sp,
                                maxLines = 1,
                                overflow = TextOverflow.Ellipsis
                            )
                            LinearProgressIndicator(
                                progress = { pct },
                                modifier = Modifier
                                    .fillMaxWidth()
                                    .height(5.dp)
                                    .clip(RoundedCornerShape(999.dp))
                            )
                        }
                        OutlinedButton(
                            onClick = { onStudyLesson(l.lesson) },
                            modifier = Modifier.heightIn(min = 48.dp),
                            contentPadding = PaddingValues(horizontal = 12.dp),
                            shape = RoundedCornerShape(10.dp)
                        ) {
                            Text(
                                if (l.due > 0) "Ôn ${l.due}" else "Ôn lại",
                                fontSize = 12.5.sp,
                                maxLines = 1,
                                softWrap = false
                            )
                        }
                    }
                }
            }
        }
        Spacer(Modifier.height(4.dp))
    }
}

@Composable
private fun StatMiniCard(
    modifier: Modifier = Modifier,
    title: String,
    value: String,
    sub: String
) {
    val kotoColors = LocalKotoColors.current
    Card(
        modifier = modifier,
        colors = CardDefaults.cardColors(containerColor = MaterialTheme.colorScheme.surface),
        border = kotoCardBorder(),
        shape = RoundedCornerShape(16.dp)
    ) {
        Column(
            modifier = Modifier.padding(horizontal = 12.dp, vertical = 12.dp),
            verticalArrangement = Arrangement.spacedBy(2.dp)
        ) {
            Text(
                title,
                fontSize = 11.sp,
                color = MaterialTheme.colorScheme.onSurfaceVariant,
                maxLines = 1,
                overflow = TextOverflow.Ellipsis
            )
            Text(
                value,
                fontSize = 18.sp,
                fontWeight = FontWeight.ExtraBold,
                color = kotoColors.accentText,
                maxLines = 1,
                overflow = TextOverflow.Ellipsis
            )
            Text(
                sub,
                fontSize = 10.5.sp,
                color = MaterialTheme.colorScheme.onSurfaceVariant,
                maxLines = 1,
                overflow = TextOverflow.Ellipsis
            )
        }
    }
}
