package com.nihongo.app.ui.components

import androidx.compose.foundation.Canvas
import androidx.compose.foundation.background
import androidx.compose.foundation.border
import androidx.compose.foundation.clickable
import androidx.compose.foundation.gestures.detectDragGestures
import androidx.compose.foundation.horizontalScroll
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.BoxWithConstraints
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.ExperimentalLayoutApi
import androidx.compose.foundation.layout.FlowRow
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.heightIn
import androidx.compose.foundation.layout.navigationBarsPadding
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.layout.width
import androidx.compose.foundation.lazy.LazyColumn
import androidx.compose.foundation.lazy.items
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.material3.ExperimentalMaterial3Api
import androidx.compose.material3.HorizontalDivider
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.ModalBottomSheet
import androidx.compose.material3.Surface
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.mutableStateListOf
import androidx.compose.runtime.remember
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.geometry.Offset
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.Path
import androidx.compose.ui.graphics.PathEffect
import androidx.compose.ui.graphics.StrokeCap
import androidx.compose.ui.graphics.StrokeJoin
import androidx.compose.ui.graphics.drawscope.Stroke
import androidx.compose.ui.input.pointer.pointerInput
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.text.style.TextAlign
import androidx.compose.ui.text.style.TextOverflow
import androidx.compose.ui.unit.Dp
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp
import uniffi.nihongo_core.DailyStat
import uniffi.nihongo_core.LessonSummary
import uniffi.nihongo_core.PitchMora
import uniffi.nihongo_core.RubySegment
import uniffi.nihongo_core.StrokePoint

@OptIn(ExperimentalLayoutApi::class)
@Composable
fun FuriganaText(
    segments: List<RubySegment>,
    modifier: Modifier = Modifier,
    fontSizeSp: Float = 30f
) {
    FlowRow(
        modifier = modifier,
        horizontalArrangement = Arrangement.spacedBy(2.dp),
        verticalArrangement = Arrangement.Bottom
    ) {
        segments.forEach { seg ->
            Column(horizontalAlignment = Alignment.CenterHorizontally) {
                Text(
                    text = seg.ruby ?: "",
                    fontSize = (fontSizeSp * 0.38f).sp,
                    color = MaterialTheme.colorScheme.primary,
                    fontWeight = FontWeight.SemiBold,
                    lineHeight = (fontSizeSp * 0.44f).sp,
                    maxLines = 1,
                    softWrap = false
                )
                Text(
                    text = seg.base,
                    fontSize = fontSizeSp.sp,
                    fontWeight = FontWeight.Bold,
                    color = MaterialTheme.colorScheme.onSurface,
                    maxLines = 1,
                    softWrap = false
                )
            }
        }
    }
}

@Composable
fun PitchAccentChart(morae: List<PitchMora>, modifier: Modifier = Modifier) {
    if (morae.isEmpty()) return
    val primary = MaterialTheme.colorScheme.primary
    val accent = MaterialTheme.colorScheme.secondary
    val textColor = MaterialTheme.colorScheme.onSurfaceVariant
    val cellWidthDp = 34.dp

    Surface(
        modifier = modifier.fillMaxWidth(),
        shape = RoundedCornerShape(12.dp),
        color = MaterialTheme.colorScheme.surfaceVariant.copy(alpha = 0.55f)
    ) {
        Column(
            modifier = Modifier
                .horizontalScroll(rememberScrollState())
                .padding(horizontal = 10.dp, vertical = 8.dp)
        ) {
            val totalWidth = cellWidthDp * morae.size
            Canvas(
                modifier = Modifier
                    .width(totalWidth)
                    .height(34.dp)
            ) {
                val stepPx = size.width / morae.size.coerceAtLeast(1)
                val path = Path()
                morae.forEachIndexed { i, m ->
                    val x = stepPx * (i + 0.5f)
                    val y = if (m.high) 9f else size.height - 9f
                    if (i == 0) path.moveTo(x, y) else path.lineTo(x, y)
                }
                drawPath(
                    path,
                    color = primary,
                    style = Stroke(width = 5f, cap = StrokeCap.Round, join = StrokeJoin.Round)
                )
                morae.forEachIndexed { i, m ->
                    val x = stepPx * (i + 0.5f)
                    val y = if (m.high) 9f else size.height - 9f
                    drawCircle(
                        color = if (m.dropAfter) accent else primary,
                        radius = 7f,
                        center = Offset(x, y)
                    )
                }
            }
            Row(modifier = Modifier.width(totalWidth)) {
                morae.forEach { m ->
                    Text(
                        text = m.mora,
                        fontSize = 11.sp,
                        color = textColor,
                        textAlign = TextAlign.Center,
                        maxLines = 1,
                        softWrap = false,
                        modifier = Modifier.width(cellWidthDp)
                    )
                }
            }
        }
    }
}

@Composable
fun Heatmap30Days(days: List<DailyStat>, modifier: Modifier = Modifier) {
    if (days.isEmpty()) {
        Text(
            "Chưa có dữ liệu hoạt động 30 ngày.",
            fontSize = 12.sp,
            color = MaterialTheme.colorScheme.onSurfaceVariant
        )
        return
    }
    val c0 = MaterialTheme.colorScheme.surfaceVariant
    val c1 = MaterialTheme.colorScheme.primary.copy(alpha = 0.28f)
    val c2 = MaterialTheme.colorScheme.primary.copy(alpha = 0.55f)
    val c3 = MaterialTheme.colorScheme.primary.copy(alpha = 0.80f)
    val c4 = MaterialTheme.colorScheme.primary

    val rows = days.chunked(15)
    Column(modifier = modifier.fillMaxWidth(), verticalArrangement = Arrangement.spacedBy(5.dp)) {
        rows.forEach { rowDays ->
            Row(
                modifier = Modifier.fillMaxWidth(),
                horizontalArrangement = Arrangement.spacedBy(4.dp)
            ) {
                rowDays.forEach { d ->
                    val col = when {
                        d.count == 0 -> c0
                        d.count < 5 -> c1
                        d.count < 15 -> c2
                        d.count < 30 -> c3
                        else -> c4
                    }
                    Box(
                        modifier = Modifier
                            .weight(1f)
                            .height(18.dp)
                            .clip(RoundedCornerShape(4.dp))
                            .background(col)
                    )
                }
                repeat((15 - rowDays.size).coerceAtLeast(0)) {
                    Spacer(modifier = Modifier.weight(1f))
                }
            }
        }
        Row(
            modifier = Modifier
                .fillMaxWidth()
                .padding(top = 4.dp),
            horizontalArrangement = Arrangement.SpaceBetween,
            verticalAlignment = Alignment.CenterVertically
        ) {
            val activeDays = days.count { it.count > 0 }
            Text(
                text = "Hoạt động $activeDays/${days.size} ngày",
                fontSize = 11.sp,
                color = MaterialTheme.colorScheme.onSurfaceVariant,
                maxLines = 1,
                overflow = TextOverflow.Ellipsis,
                modifier = Modifier.weight(1f)
            )
            Row(horizontalArrangement = Arrangement.spacedBy(3.dp), verticalAlignment = Alignment.CenterVertically) {
                Text("Ít", fontSize = 10.sp, color = MaterialTheme.colorScheme.onSurfaceVariant)
                listOf(c0, c1, c2, c3, c4).forEach { col ->
                    Box(
                        modifier = Modifier
                            .size(10.dp)
                            .clip(RoundedCornerShape(2.dp))
                            .background(col)
                    )
                }
                Text("Nhiều", fontSize = 10.sp, color = MaterialTheme.colorScheme.onSurfaceVariant)
            }
        }
    }
}

@Composable
fun KanjiDrawCanvas(
    strokes: List<List<StrokePoint>>,
    onAddStroke: (List<StrokePoint>) -> Unit,
    modifier: Modifier = Modifier,
    guideChar: String? = null,
    maxSize: Dp = 248.dp
) {
    val active = remember { mutableStateListOf<StrokePoint>() }
    val strokeColor = MaterialTheme.colorScheme.primary
    val gridColor = MaterialTheme.colorScheme.outlineVariant

    BoxWithConstraints(
        modifier = modifier.fillMaxWidth(),
        contentAlignment = Alignment.Center
    ) {
        val boxSize = if (maxWidth < maxSize) maxWidth else maxSize
        Box(
            modifier = Modifier
                .size(boxSize)
                .clip(RoundedCornerShape(18.dp))
                .background(MaterialTheme.colorScheme.surface)
                .border(1.5.dp, MaterialTheme.colorScheme.outline, RoundedCornerShape(18.dp)),
            contentAlignment = Alignment.Center
        ) {
            if (!guideChar.isNullOrBlank()) {
                Text(
                    text = guideChar,
                    fontSize = (boxSize.value * 0.62f).sp,
                    fontWeight = FontWeight.Normal,
                    color = MaterialTheme.colorScheme.onSurface.copy(alpha = 0.12f)
                )
            }
            Canvas(
                modifier = Modifier
                    .fillMaxSize()
                    .pointerInput(guideChar) {
                        detectDragGestures(
                            onDragStart = { offset ->
                                active.clear()
                                active.add(StrokePoint(offset.x, offset.y))
                            },
                            onDrag = { change, _ ->
                                change.consume()
                                active.add(StrokePoint(change.position.x, change.position.y))
                            },
                            onDragEnd = {
                                if (active.size >= 2) {
                                    onAddStroke(active.toList())
                                }
                                active.clear()
                            }
                        )
                    }
            ) {
                val dashEffect = PathEffect.dashPathEffect(floatArrayOf(10f, 10f), 0f)
                drawLine(
                    color = gridColor,
                    start = Offset(size.width / 2f, 0f),
                    end = Offset(size.width / 2f, size.height),
                    strokeWidth = 2f,
                    pathEffect = dashEffect
                )
                drawLine(
                    color = gridColor,
                    start = Offset(0f, size.height / 2f),
                    end = Offset(size.width, size.height / 2f),
                    strokeWidth = 2f,
                    pathEffect = dashEffect
                )

                val drawPolyline = { pts: List<StrokePoint>, color: Color ->
                    if (pts.size >= 2) {
                        val p = Path().apply {
                            moveTo(pts.first().x, pts.first().y)
                            pts.drop(1).forEach { lineTo(it.x, it.y) }
                        }
                        drawPath(
                            p,
                            color = color,
                            style = Stroke(width = 11f, cap = StrokeCap.Round, join = StrokeJoin.Round)
                        )
                    }
                }
                strokes.forEach { drawPolyline(it, strokeColor) }
                drawPolyline(active, strokeColor.copy(alpha = 0.85f))
            }
        }
    }
}

@OptIn(ExperimentalMaterial3Api::class)
@Composable
fun LessonPickerSheet(
    lessons: List<LessonSummary>,
    selectedLesson: Int,
    onSelect: (Int) -> Unit,
    onDismiss: () -> Unit
) {
    ModalBottomSheet(onDismissRequest = onDismiss) {
        Column(
            modifier = Modifier
                .fillMaxWidth()
                .navigationBarsPadding()
                .padding(horizontal = 20.dp, vertical = 8.dp)
        ) {
            Text("Chọn bài học", fontWeight = FontWeight.Bold, fontSize = 18.sp)
            Spacer(Modifier.height(10.dp))
            LazyColumn(
                modifier = Modifier.heightIn(max = 380.dp),
                verticalArrangement = Arrangement.spacedBy(2.dp)
            ) {
                item {
                    val isSel = selectedLesson == -1
                    Row(
                        modifier = Modifier
                            .fillMaxWidth()
                            .clip(RoundedCornerShape(10.dp))
                            .background(if (isSel) MaterialTheme.colorScheme.primaryContainer else Color.Transparent)
                            .clickable { onSelect(-1); onDismiss() }
                            .padding(horizontal = 12.dp, vertical = 12.dp),
                        horizontalArrangement = Arrangement.SpaceBetween,
                        verticalAlignment = Alignment.CenterVertically
                    ) {
                        Text(
                            "Tất cả bài học",
                            fontWeight = if (isSel) FontWeight.Bold else FontWeight.Medium,
                            color = if (isSel) MaterialTheme.colorScheme.onPrimaryContainer else MaterialTheme.colorScheme.onSurface,
                            modifier = Modifier.weight(1f)
                        )
                        Text("${lessons.sumOf { it.total }} từ", fontSize = 12.sp)
                    }
                    HorizontalDivider()
                }
                items(lessons, key = { it.lesson }) { l ->
                    val isSel = selectedLesson == l.lesson
                    Row(
                        modifier = Modifier
                            .fillMaxWidth()
                            .clip(RoundedCornerShape(10.dp))
                            .background(if (isSel) MaterialTheme.colorScheme.primaryContainer else Color.Transparent)
                            .clickable { onSelect(l.lesson); onDismiss() }
                            .padding(horizontal = 12.dp, vertical = 12.dp),
                        horizontalArrangement = Arrangement.SpaceBetween,
                        verticalAlignment = Alignment.CenterVertically
                    ) {
                        Text(
                            "Bài ${l.lesson} · ${l.title}",
                            fontWeight = if (isSel) FontWeight.Bold else FontWeight.Medium,
                            fontSize = 14.sp,
                            maxLines = 2,
                            overflow = TextOverflow.Ellipsis,
                            color = if (isSel) MaterialTheme.colorScheme.onPrimaryContainer else MaterialTheme.colorScheme.onSurface,
                            modifier = Modifier
                                .weight(1f)
                                .padding(end = 8.dp)
                        )
                        Text("${l.total} từ", fontSize = 12.sp, color = MaterialTheme.colorScheme.onSurfaceVariant)
                    }
                }
            }
            Spacer(Modifier.height(12.dp))
        }
    }
}
