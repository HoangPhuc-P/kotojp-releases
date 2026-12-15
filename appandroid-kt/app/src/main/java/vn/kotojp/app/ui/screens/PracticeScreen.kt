package vn.kotojp.app.ui.screens

import androidx.compose.animation.core.animateFloatAsState
import androidx.compose.foundation.BorderStroke
import androidx.compose.foundation.clickable
import androidx.compose.foundation.horizontalScroll
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.PaddingValues
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.Spacer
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
import androidx.compose.material3.FilterChip
import androidx.compose.material3.Icon
import androidx.compose.material3.LinearProgressIndicator
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.OutlinedButton
import androidx.compose.material3.OutlinedTextField
import androidx.compose.material3.SegmentedButton
import androidx.compose.material3.SegmentedButtonDefaults
import androidx.compose.material3.SingleChoiceSegmentedButtonRow
import androidx.compose.material3.Surface
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableIntStateOf
import androidx.compose.runtime.mutableStateListOf
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.rememberCoroutineScope
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.graphicsLayer
import androidx.compose.ui.hapticfeedback.HapticFeedbackType
import androidx.compose.ui.platform.LocalHapticFeedback
import androidx.compose.ui.res.painterResource
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.text.style.TextAlign
import androidx.compose.ui.text.style.TextOverflow
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp
import vn.kotojp.app.KotoJpViewModel
import vn.kotojp.app.R
import vn.kotojp.app.UiState
import vn.kotojp.app.ui.components.KanjiDrawCanvas
import vn.kotojp.app.ui.components.LessonPickerSheet
import vn.kotojp.app.ui.theme.FsrsAgain
import vn.kotojp.app.ui.theme.FsrsEasy
import vn.kotojp.app.ui.theme.FsrsGood
import vn.kotojp.app.ui.theme.FsrsHard
import vn.kotojp.app.ui.theme.kotoCardBorder
import kotlinx.coroutines.launch
import uniffi.kotojp_core.HandwritingCandidate
import uniffi.kotojp_core.QuizQuestion
import uniffi.kotojp_core.ReviewRating
import uniffi.kotojp_core.SchedulePreview
import uniffi.kotojp_core.StrokePoint

@Composable
fun PracticeScreen(
    state: UiState,
    vm: KotoJpViewModel,
    initialMode: Int = 0,
    initialKanjiChar: String? = null,
    navNonce: Int = 0
) {
    var mode by remember(initialMode, navNonce) { mutableIntStateOf(initialMode) } // 0=SRS, 1=Quiz, 2=Typing, 3=Writing

    Column(
        modifier = Modifier
            .fillMaxSize()
            .padding(horizontal = 16.dp, vertical = 6.dp),
        verticalArrangement = Arrangement.spacedBy(10.dp)
    ) {
        val modeLabels = listOf("Thẻ nhớ", "Trắc nghiệm", "Gõ chữ", "Tập viết")
        SingleChoiceSegmentedButtonRow(modifier = Modifier.fillMaxWidth()) {
            modeLabels.forEachIndexed { idx, label ->
                SegmentedButton(
                    selected = mode == idx,
                    onClick = { mode = idx },
                    shape = SegmentedButtonDefaults.itemShape(index = idx, count = modeLabels.size),
                    label = {
                        Text(
                            label,
                            fontSize = 12.sp,
                            maxLines = 1,
                            softWrap = false,
                            overflow = TextOverflow.Ellipsis
                        )
                    }
                )
            }
        }

        when (mode) {
            0 -> FlashcardSubScreen(state, vm, navNonce)
            1 -> QuizSubScreen(state, vm)
            2 -> TypingSubScreen(state, vm)
            else -> WritingSubScreen(state, vm, initialKanjiChar, navNonce)
        }
    }
}

@Composable
private fun FlashcardSubScreen(state: UiState, vm: KotoJpViewModel, navNonce: Int) {
    val cards = state.dueCards
    var idx by remember(state.dueSessionId, navNonce) { mutableIntStateOf(0) }
    var flipped by remember(state.dueSessionId, navNonce) { mutableStateOf(false) }
    var preview by remember { mutableStateOf<SchedulePreview?>(null) }
    val haptic = LocalHapticFeedback.current

    if (cards.isEmpty() || idx >= cards.size) {
        Box(modifier = Modifier.fillMaxSize(), contentAlignment = Alignment.Center) {
            Column(
                horizontalAlignment = Alignment.CenterHorizontally,
                verticalArrangement = Arrangement.spacedBy(10.dp),
                modifier = Modifier.padding(20.dp)
            ) {
                Text("Đã ôn hết hàng đợi hiện tại!", fontWeight = FontWeight.Bold, fontSize = 18.sp, textAlign = TextAlign.Center)
                Text(
                    "Bạn có thể tải thêm thẻ mới hoặc chọn bài học trong tab Khóa học.",
                    fontSize = 13.sp,
                    color = MaterialTheme.colorScheme.onSurfaceVariant,
                    textAlign = TextAlign.Center
                )
                Button(onClick = { idx = 0; flipped = false; vm.loadDueCards(-1) }) {
                    Text("Tải thêm thẻ")
                }
            }
        }
        return
    }

    val card = cards[idx]
    LaunchedEffect(card.id) {
        preview = vm.previewSchedule(card.id)
    }
    val rot by animateFloatAsState(targetValue = if (flipped) 180f else 0f, label = "fcFlip")

    Column(modifier = Modifier.fillMaxSize(), verticalArrangement = Arrangement.spacedBy(10.dp)) {
        LinearProgressIndicator(
            progress = { (idx + 1).toFloat() / cards.size.coerceAtLeast(1) },
            modifier = Modifier
                .fillMaxWidth()
                .height(6.dp)
                .clip(RoundedCornerShape(999.dp))
        )
        Row(
            modifier = Modifier.fillMaxWidth(),
            horizontalArrangement = Arrangement.SpaceBetween,
            verticalAlignment = Alignment.CenterVertically
        ) {
            Text(
                "Thẻ ${idx + 1}/${cards.size} · Bài ${card.lesson}",
                fontSize = 13.sp,
                color = MaterialTheme.colorScheme.onSurfaceVariant,
                maxLines = 1,
                overflow = TextOverflow.Ellipsis,
                modifier = Modifier.weight(1f)
            )
            OutlinedButton(
                onClick = { vm.speak(card.hiragana.ifBlank { card.kanji }) },
                contentPadding = PaddingValues(horizontal = 12.dp, vertical = 4.dp)
            ) {
                Icon(painterResource(R.drawable.ic_ui_speaker), contentDescription = null, modifier = Modifier.size(16.dp))
                Spacer(Modifier.width(6.dp))
                Text("Nghe", fontSize = 13.sp, maxLines = 1, softWrap = false)
            }
        }

        Card(
            modifier = Modifier
                .fillMaxWidth()
                .weight(1f)
                .heightIn(min = 180.dp)
                .graphicsLayer {
                    rotationY = rot
                    cameraDistance = 12f * density
                }
                .clickable {
                    flipped = !flipped
                    haptic.performHapticFeedback(HapticFeedbackType.TextHandleMove)
                    if (flipped) vm.speak(card.hiragana.ifBlank { card.kanji })
                },
            shape = RoundedCornerShape(24.dp),
            border = kotoCardBorder(),
            colors = CardDefaults.cardColors(containerColor = MaterialTheme.colorScheme.surface)
        ) {
            Box(
                modifier = Modifier
                    .fillMaxSize()
                    .padding(20.dp),
                contentAlignment = Alignment.Center
            ) {
                if (rot <= 90f) {
                    val frontFontSp = when {
                        card.kanji.length <= 4 -> 44.sp
                        card.kanji.length <= 8 -> 32.sp
                        else -> 24.sp
                    }
                    Column(
                        modifier = Modifier.verticalScroll(rememberScrollState()),
                        horizontalAlignment = Alignment.CenterHorizontally
                    ) {
                        if (card.wordType.isNotBlank()) {
                            Surface(
                                shape = RoundedCornerShape(999.dp),
                                color = MaterialTheme.colorScheme.primaryContainer
                            ) {
                                Text(
                                    card.wordType,
                                    fontSize = 11.sp,
                                    fontWeight = FontWeight.SemiBold,
                                    color = MaterialTheme.colorScheme.onPrimaryContainer,
                                    modifier = Modifier.padding(horizontal = 10.dp, vertical = 3.dp)
                                )
                            }
                            Spacer(Modifier.height(12.dp))
                        }
                        Text(
                            card.kanji,
                            fontSize = frontFontSp,
                            lineHeight = (frontFontSp.value * 1.2f).sp,
                            fontWeight = FontWeight.ExtraBold,
                            textAlign = TextAlign.Center
                        )
                        Spacer(Modifier.height(16.dp))
                        Text(
                            "Chạm vào thẻ để lật đáp án",
                            fontSize = 12.sp,
                            color = MaterialTheme.colorScheme.onSurfaceVariant
                        )
                    }
                } else {
                    Column(
                        modifier = Modifier
                            .graphicsLayer { rotationY = 180f }
                            .verticalScroll(rememberScrollState()),
                        horizontalAlignment = Alignment.CenterHorizontally
                    ) {
                        Text(
                            card.hiragana,
                            fontSize = 25.sp,
                            fontWeight = FontWeight.Bold,
                            color = MaterialTheme.colorScheme.primary,
                            textAlign = TextAlign.Center
                        )
                        Text(
                            "${card.romaji} · ${card.hanviet}",
                            fontSize = 13.sp,
                            color = MaterialTheme.colorScheme.onSurfaceVariant,
                            textAlign = TextAlign.Center
                        )
                        Spacer(Modifier.height(10.dp))
                        Text(
                            card.meaning,
                            fontSize = 19.sp,
                            fontWeight = FontWeight.Bold,
                            textAlign = TextAlign.Center
                        )
                        if (card.exampleJp.isNotBlank()) {
                            Spacer(Modifier.height(12.dp))
                            Text(
                                card.exampleJp,
                                fontSize = 14.sp,
                                fontWeight = FontWeight.SemiBold,
                                textAlign = TextAlign.Center
                            )
                            if (card.exampleVi.isNotBlank()) {
                                Spacer(Modifier.height(4.dp))
                                Text(
                                    card.exampleVi,
                                    fontSize = 12.sp,
                                    color = MaterialTheme.colorScheme.onSurfaceVariant,
                                    textAlign = TextAlign.Center
                                )
                            }
                        }
                        Spacer(Modifier.height(12.dp))
                        Row(horizontalArrangement = Arrangement.spacedBy(8.dp)) {
                            if (card.exampleJp.isNotBlank()) {
                                OutlinedButton(
                                    onClick = { vm.speak(card.exampleJp) },
                                    contentPadding = PaddingValues(horizontal = 10.dp, vertical = 4.dp)
                                ) {
                                    Text("Đọc ví dụ", fontSize = 12.sp, maxLines = 1, softWrap = false)
                                }
                            }
                            OutlinedButton(
                                onClick = { vm.toggleFavorite(card.id) },
                                contentPadding = PaddingValues(horizontal = 10.dp, vertical = 4.dp)
                            ) {
                                Text(
                                    if (card.isFavorite) "★ Đã thích" else "☆ Thích",
                                    fontSize = 12.sp,
                                    maxLines = 1,
                                    softWrap = false
                                )
                            }
                        }
                    }
                }
            }
        }

        if (!flipped) {
            Button(
                onClick = {
                    flipped = true
                    haptic.performHapticFeedback(HapticFeedbackType.TextHandleMove)
                    vm.speak(card.hiragana.ifBlank { card.kanji })
                },
                modifier = Modifier
                    .fillMaxWidth()
                    .heightIn(min = 50.dp),
                shape = RoundedCornerShape(14.dp)
            ) {
                Text("Hiện đáp án", fontWeight = FontWeight.Bold, fontSize = 15.sp)
            }
        } else {
            val p = preview
            val kotoColors = vn.kotojp.app.ui.theme.LocalKotoColors.current
            Row(modifier = Modifier.fillMaxWidth(), horizontalArrangement = Arrangement.spacedBy(6.dp)) {
                listOf(
                    listOf(ReviewRating.AGAIN, "Quên rồi", p?.againLabel ?: "", kotoColors.againBg, kotoColors.againFg, kotoColors.againColor),
                    listOf(ReviewRating.HARD, "Hơi khó", p?.hardLabel ?: "", kotoColors.hardBg, kotoColors.hardFg, kotoColors.hardColor),
                    listOf(ReviewRating.GOOD, "Nhớ tốt", p?.goodLabel ?: "", kotoColors.goodBg, kotoColors.goodFg, kotoColors.goodColor),
                    listOf(ReviewRating.EASY, "Quá dễ", p?.easyLabel ?: "", kotoColors.easyBg, kotoColors.easyFg, kotoColors.easyColor)
                ).forEach { entry ->
                    val rating = entry[0] as ReviewRating
                    val title = entry[1] as String
                    val sub = entry[2] as String
                    val bgCol = entry[3] as Color
                    val fgCol = entry[4] as Color
                    val borderCol = entry[5] as Color
                    OutlinedButton(
                        onClick = {
                            haptic.performHapticFeedback(HapticFeedbackType.LongPress)
                            vm.submitReview(card.id, rating)
                            idx += 1
                            flipped = false
                        },
                        modifier = Modifier
                            .weight(1f)
                            .heightIn(min = 56.dp),
                        contentPadding = PaddingValues(horizontal = 4.dp, vertical = 8.dp),
                        border = BorderStroke(1.5.dp, borderCol),
                        colors = ButtonDefaults.outlinedButtonColors(containerColor = bgCol, contentColor = fgCol),
                        shape = RoundedCornerShape(12.dp)
                    ) {
                        Column(horizontalAlignment = Alignment.CenterHorizontally) {
                            Text(title, fontSize = 12.sp, fontWeight = FontWeight.Bold, color = fgCol, maxLines = 1, softWrap = false)
                            if (sub.isNotBlank()) {
                                Text(
                                    sub,
                                    fontSize = 10.sp,
                                    fontWeight = FontWeight.SemiBold,
                                    color = fgCol,
                                    maxLines = 1,
                                    softWrap = false,
                                    overflow = TextOverflow.Ellipsis
                                )
                            }
                        }
                    }
                }
            }
        }
    }
}

@Composable
private fun QuizSubScreen(state: UiState, vm: KotoJpViewModel) {
    var mode by remember { mutableStateOf("meaning") }
    var lessonFilter by remember { mutableIntStateOf(-1) }
    var showLessonPicker by remember { mutableStateOf(false) }
    var questions by remember { mutableStateOf<List<QuizQuestion>>(emptyList()) }
    var idx by remember { mutableIntStateOf(0) }
    var score by remember { mutableIntStateOf(0) }
    var selectedIdx by remember { mutableIntStateOf(-1) }
    val scope = rememberCoroutineScope()

    LaunchedEffect(mode, lessonFilter) {
        questions = vm.generateQuiz(lessonFilter, mode, 10)
        idx = 0
        score = 0
        selectedIdx = -1
    }

    Column(
        modifier = Modifier
            .fillMaxSize()
            .verticalScroll(rememberScrollState()),
        verticalArrangement = Arrangement.spacedBy(10.dp)
    ) {
        Row(
            modifier = Modifier
                .fillMaxWidth()
                .horizontalScroll(rememberScrollState()),
            horizontalArrangement = Arrangement.spacedBy(6.dp)
        ) {
            FilterChip(
                selected = lessonFilter != -1,
                onClick = { showLessonPicker = true },
                label = { Text(if (lessonFilter == -1) "Bài: Tất cả ▾" else "Bài $lessonFilter ▾", maxLines = 1, softWrap = false) }
            )
            listOf("meaning" to "Nghĩa", "reading" to "Âm đọc", "fill_blank" to "Điền câu").forEach { (m, l) ->
                FilterChip(selected = mode == m, onClick = { mode = m }, label = { Text(l, maxLines = 1, softWrap = false) })
            }
        }

        val q = questions.getOrNull(idx)
        if (q == null) {
            Card(
                modifier = Modifier.fillMaxWidth(),
                colors = CardDefaults.cardColors(containerColor = MaterialTheme.colorScheme.surface),
                border = kotoCardBorder(),
                shape = RoundedCornerShape(18.dp)
            ) {
                Column(
                    horizontalAlignment = Alignment.CenterHorizontally,
                    modifier = Modifier
                        .fillMaxWidth()
                        .padding(24.dp),
                    verticalArrangement = Arrangement.spacedBy(10.dp)
                ) {
                    val total = questions.size.coerceAtLeast(1)
                    val pct = (score * 100) / total
                    Text("Hoàn thành Quiz!", fontSize = 18.sp, fontWeight = FontWeight.Bold)
                    Text(
                        "Kết quả: $score / ${questions.size} ($pct%)",
                        fontSize = 22.sp,
                        fontWeight = FontWeight.ExtraBold,
                        color = MaterialTheme.colorScheme.primary
                    )
                    Button(
                        onClick = {
                            scope.launch {
                                questions = vm.generateQuiz(lessonFilter, mode, 10)
                                idx = 0; score = 0; selectedIdx = -1
                            }
                        },
                        modifier = Modifier
                            .fillMaxWidth()
                            .heightIn(min = 46.dp),
                        shape = RoundedCornerShape(12.dp)
                    ) { Text("Làm bộ mới") }
                }
            }
        } else {
            val answered = selectedIdx != -1
            LinearProgressIndicator(
                progress = { (idx + 1).toFloat() / questions.size.coerceAtLeast(1) },
                modifier = Modifier
                    .fillMaxWidth()
                    .height(6.dp)
                    .clip(RoundedCornerShape(999.dp))
            )
            Card(
                colors = CardDefaults.cardColors(containerColor = MaterialTheme.colorScheme.surface),
                border = kotoCardBorder(),
                shape = RoundedCornerShape(18.dp)
            ) {
                Column(modifier = Modifier.padding(16.dp), verticalArrangement = Arrangement.spacedBy(10.dp)) {
                    Row(modifier = Modifier.fillMaxWidth(), horizontalArrangement = Arrangement.SpaceBetween) {
                        Text("Câu ${idx + 1}/${questions.size}", fontSize = 12.sp, color = MaterialTheme.colorScheme.onSurfaceVariant)
                        Text("Điểm: $score", fontSize = 12.sp, fontWeight = FontWeight.Bold, color = MaterialTheme.colorScheme.primary)
                    }
                    Text(q.prompt, fontSize = 23.sp, fontWeight = FontWeight.Bold, lineHeight = 30.sp)
                    if (q.subPrompt.isNotBlank()) {
                        Text(q.subPrompt, fontSize = 13.sp, color = MaterialTheme.colorScheme.onSurfaceVariant)
                    }
                    val letters = listOf("A", "B", "C", "D")
                    q.options.forEachIndexed { oIdx, opt ->
                        val isCorrect = oIdx == q.correctIndex
                        val isChosen = oIdx == selectedIdx
                        val kotoColors = vn.kotojp.app.ui.theme.LocalKotoColors.current
                        val borderColor = when {
                            !answered -> kotoColors.borderStrong
                            isCorrect -> kotoColors.goodColor
                            isChosen -> kotoColors.againColor
                            else -> MaterialTheme.colorScheme.outlineVariant
                        }
                        val bgColor = when {
                            !answered -> MaterialTheme.colorScheme.surfaceVariant
                            isCorrect -> kotoColors.goodBg
                            isChosen -> kotoColors.againBg
                            else -> Color.Transparent
                        }
                        val fgText = when {
                            !answered -> MaterialTheme.colorScheme.onSurface
                            isCorrect -> kotoColors.goodFg
                            isChosen -> kotoColors.againFg
                            else -> MaterialTheme.colorScheme.onSurfaceVariant
                        }
                        OutlinedButton(
                            onClick = {
                                if (!answered) {
                                    selectedIdx = oIdx
                                    if (isCorrect) score += 1
                                }
                            },
                            modifier = Modifier
                                .fillMaxWidth()
                                .heightIn(min = 48.dp),
                            contentPadding = PaddingValues(horizontal = 12.dp, vertical = 10.dp),
                            shape = RoundedCornerShape(12.dp),
                            border = BorderStroke(if (answered && (isCorrect || isChosen)) 2.dp else 1.dp, borderColor),
                            colors = ButtonDefaults.outlinedButtonColors(containerColor = bgColor)
                        ) {
                            Row(
                                modifier = Modifier.fillMaxWidth(),
                                verticalAlignment = Alignment.CenterVertically,
                                horizontalArrangement = Arrangement.spacedBy(10.dp)
                            ) {
                                Surface(
                                    shape = RoundedCornerShape(6.dp),
                                    color = MaterialTheme.colorScheme.surfaceVariant
                                ) {
                                    Text(
                                        text = letters.getOrElse(oIdx) { "${oIdx + 1}" },
                                        fontSize = 11.sp,
                                        fontWeight = FontWeight.Bold,
                                        color = MaterialTheme.colorScheme.onSurfaceVariant,
                                        modifier = Modifier.padding(horizontal = 7.dp, vertical = 3.dp)
                                    )
                                }
                                Text(
                                    text = opt,
                                    modifier = Modifier.weight(1f),
                                    textAlign = TextAlign.Start,
                                    fontWeight = FontWeight.SemiBold,
                                    color = fgText
                                )
                            }
                        }
                    }
                    if (answered) {
                        if (q.hint.isNotBlank()) {
                            Text("Gợi ý: ${q.hint}", fontSize = 12.sp, color = MaterialTheme.colorScheme.onSurfaceVariant)
                        }
                        Button(
                            onClick = { idx += 1; selectedIdx = -1 },
                            modifier = Modifier
                                .fillMaxWidth()
                                .heightIn(min = 46.dp),
                            shape = RoundedCornerShape(12.dp)
                        ) { Text("Câu tiếp theo") }
                    }
                }
            }
        }
    }

    if (showLessonPicker) {
        LessonPickerSheet(
            lessons = state.lessons,
            selectedLesson = lessonFilter,
            onSelect = { lessonFilter = it },
            onDismiss = { showLessonPicker = false }
        )
    }
}

@Composable
private fun TypingSubScreen(state: UiState, vm: KotoJpViewModel) {
    val list = state.dueCards.ifEmpty { state.vocabResults }
    var idx by remember { mutableIntStateOf(0) }
    var input by remember { mutableStateOf("") }
    var showHint by remember { mutableStateOf(false) }

    if (list.isEmpty()) {
        Box(modifier = Modifier.fillMaxSize(), contentAlignment = Alignment.Center) {
            Column(horizontalAlignment = Alignment.CenterHorizontally, verticalArrangement = Arrangement.spacedBy(10.dp)) {
                Text("Chưa có từ vựng để luyện gõ", fontWeight = FontWeight.Bold)
                Button(onClick = { vm.searchVocab("", -1, 0) }) { Text("Tải bộ từ vựng") }
            }
        }
        return
    }

    val safeIdx = idx.coerceIn(0, list.lastIndex)
    val v = list[safeIdx]
    val kana = vm.toKana(input)
    val expected = v.hiragana.split("/").firstOrNull()?.trim() ?: ""
    val matched = kana == expected && expected.isNotEmpty()

    Column(
        modifier = Modifier
            .fillMaxSize()
            .verticalScroll(rememberScrollState()),
        verticalArrangement = Arrangement.spacedBy(12.dp)
    ) {
        Card(
            colors = CardDefaults.cardColors(containerColor = MaterialTheme.colorScheme.surface),
            border = kotoCardBorder(),
            shape = RoundedCornerShape(18.dp)
        ) {
            Column(modifier = Modifier.padding(18.dp), verticalArrangement = Arrangement.spacedBy(10.dp)) {
                Row(
                    modifier = Modifier.fillMaxWidth(),
                    horizontalArrangement = Arrangement.SpaceBetween,
                    verticalAlignment = Alignment.CenterVertically
                ) {
                    Text(
                        "Từ ${safeIdx + 1}/${list.size} · Bài ${v.lesson}",
                        fontSize = 12.sp,
                        color = MaterialTheme.colorScheme.onSurfaceVariant
                    )
                    OutlinedButton(
                        onClick = { vm.speak(v.hiragana.ifBlank { v.kanji }) },
                        contentPadding = PaddingValues(horizontal = 10.dp, vertical = 4.dp)
                    ) {
                        Icon(painterResource(R.drawable.ic_ui_speaker), contentDescription = null, modifier = Modifier.size(14.dp))
                        Spacer(Modifier.width(4.dp))
                        Text("Nghe", fontSize = 12.sp, maxLines = 1, softWrap = false)
                    }
                }
                Text(
                    v.kanji,
                    fontSize = if (v.kanji.length <= 6) 36.sp else 26.sp,
                    fontWeight = FontWeight.ExtraBold
                )
                Text(v.meaning, fontSize = 15.sp, fontWeight = FontWeight.Medium)
                if (showHint) {
                    Text("Gợi ý: $expected (${v.romaji})", fontSize = 13.sp, color = MaterialTheme.colorScheme.primary)
                }
                OutlinedTextField(
                    value = input,
                    onValueChange = { input = it },
                    modifier = Modifier.fillMaxWidth(),
                    label = { Text("Gõ Romaji -> Kana") },
                    singleLine = true,
                    shape = RoundedCornerShape(12.dp)
                )
                val matchCol = vn.kotojp.app.ui.theme.LocalKotoColors.current.goodColor
                Text(
                    text = if (matched) "Chính xác! IME: $kana ✓" else "IME: $kana",
                    fontSize = 18.sp,
                    fontWeight = if (matched) FontWeight.Bold else FontWeight.Medium,
                    color = if (matched) matchCol else MaterialTheme.colorScheme.primary
                )
                Row(modifier = Modifier.fillMaxWidth(), horizontalArrangement = Arrangement.spacedBy(8.dp)) {
                    OutlinedButton(
                        onClick = { showHint = !showHint },
                        modifier = Modifier
                            .weight(1f)
                            .heightIn(min = 44.dp),
                        contentPadding = PaddingValues(horizontal = 8.dp, vertical = 8.dp),
                        shape = RoundedCornerShape(12.dp)
                    ) { Text(if (showHint) "Ẩn gợi ý" else "Gợi ý", maxLines = 1, softWrap = false) }
                    Button(
                        onClick = {
                            idx = (safeIdx + 1) % list.size
                            input = ""
                            showHint = false
                        },
                        modifier = Modifier
                            .weight(1f)
                            .heightIn(min = 44.dp),
                        contentPadding = PaddingValues(horizontal = 8.dp, vertical = 8.dp),
                        shape = RoundedCornerShape(12.dp)
                    ) { Text("Từ tiếp", maxLines = 1, softWrap = false) }
                }
            }
        }
    }
}

@Composable
private fun WritingSubScreen(
    state: UiState,
    vm: KotoJpViewModel,
    initialKanjiChar: String?,
    navNonce: Int
) {
    val kanjis = state.kanjiList
    if (kanjis.isEmpty()) {
        Box(modifier = Modifier.fillMaxSize(), contentAlignment = Alignment.Center) {
            Column(horizontalAlignment = Alignment.CenterHorizontally, verticalArrangement = Arrangement.spacedBy(10.dp)) {
                Text("Chưa có chữ Kanji nào đang chọn", fontWeight = FontWeight.Bold)
                Button(onClick = { vm.filterKanji("") }) { Text("Tải lại Kanji N3") }
            }
        }
        return
    }

    var idx by remember(navNonce, initialKanjiChar) {
        val startIdx = if (!initialKanjiChar.isNullOrBlank()) {
            kanjis.indexOfFirst { it.kanji == initialKanjiChar }.coerceAtLeast(0)
        } else 0
        mutableIntStateOf(startIdx)
    }
    var showGuide by remember { mutableStateOf(true) }
    var checkResult by remember { mutableStateOf("") }
    val strokes = remember { mutableStateListOf<List<StrokePoint>>() }
    val scope = rememberCoroutineScope()
    val safeIdx = idx.coerceIn(0, kanjis.lastIndex)
    val k = kanjis[safeIdx]

    Column(
        modifier = Modifier
            .fillMaxSize()
            .verticalScroll(rememberScrollState()),
        horizontalAlignment = Alignment.CenterHorizontally,
        verticalArrangement = Arrangement.spacedBy(10.dp)
    ) {
        Text(
            "${k.kanji} · ${k.hanviet} (${k.strokeCount} nét)",
            fontSize = 21.sp,
            fontWeight = FontWeight.Bold,
            textAlign = TextAlign.Center
        )
        Text(
            "${k.onyomi} | ${k.kunyomi}",
            fontSize = 13.sp,
            color = MaterialTheme.colorScheme.onSurfaceVariant,
            textAlign = TextAlign.Center
        )
        KanjiDrawCanvas(
            strokes = strokes,
            onAddStroke = {
                strokes.add(it)
                checkResult = ""
            },
            guideChar = if (showGuide) k.kanji else null
        )
        if (checkResult.isNotBlank()) {
            Text(
                checkResult,
                fontSize = 13.sp,
                fontWeight = FontWeight.SemiBold,
                color = MaterialTheme.colorScheme.primary,
                textAlign = TextAlign.Center
            )
        }
        Row(
            modifier = Modifier.horizontalScroll(rememberScrollState()),
            horizontalArrangement = Arrangement.spacedBy(8.dp)
        ) {
            FilterChip(
                selected = showGuide,
                onClick = { showGuide = !showGuide },
                label = { Text("Mẫu mờ", maxLines = 1, softWrap = false) }
            )
            OutlinedButton(onClick = {
                if (strokes.isNotEmpty()) strokes.removeAt(strokes.lastIndex)
                checkResult = ""
            }) { Text("Hoàn tác", maxLines = 1, softWrap = false) }
            OutlinedButton(onClick = {
                strokes.clear()
                checkResult = ""
            }) { Text("Xóa", maxLines = 1, softWrap = false) }
        }
        Row(modifier = Modifier.fillMaxWidth(), horizontalArrangement = Arrangement.spacedBy(8.dp)) {
            OutlinedButton(
                onClick = {
                    strokes.clear()
                    checkResult = ""
                    idx = if (safeIdx > 0) safeIdx - 1 else kanjis.lastIndex
                },
                modifier = Modifier
                    .weight(1f)
                    .heightIn(min = 44.dp),
                contentPadding = PaddingValues(horizontal = 6.dp, vertical = 8.dp)
            ) { Text("Trước", maxLines = 1, softWrap = false, overflow = TextOverflow.Ellipsis) }
            OutlinedButton(
                onClick = {
                    if (strokes.isNotEmpty()) {
                        scope.launch {
                            val cands: List<HandwritingCandidate> = vm.recognizeHandwriting(strokes.toList())
                            val top = cands.take(5).map { it.kanji }
                            checkResult = if (k.kanji in top) {
                                "Chuẩn nét! Nhận diện: ${top.joinToString(" ")}"
                            } else if (top.isNotEmpty()) {
                                "Gần giống: ${top.joinToString(" ")}"
                            } else {
                                "Chưa nhận diện được, hãy viết thêm nét."
                            }
                        }
                    }
                },
                modifier = Modifier
                    .weight(1f)
                    .heightIn(min = 44.dp),
                contentPadding = PaddingValues(horizontal = 6.dp, vertical = 8.dp)
            ) { Text("Kiểm tra", maxLines = 1, softWrap = false, overflow = TextOverflow.Ellipsis) }
            Button(
                onClick = {
                    strokes.clear()
                    checkResult = ""
                    idx = (safeIdx + 1) % kanjis.size
                },
                modifier = Modifier
                    .weight(1f)
                    .heightIn(min = 44.dp),
                contentPadding = PaddingValues(horizontal = 6.dp, vertical = 8.dp)
            ) { Text("Tiếp", maxLines = 1, softWrap = false, overflow = TextOverflow.Ellipsis) }
        }
    }
}
