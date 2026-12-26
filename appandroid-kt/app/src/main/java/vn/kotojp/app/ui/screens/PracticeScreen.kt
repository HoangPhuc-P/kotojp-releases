package vn.kotojp.app.ui.screens

import android.os.SystemClock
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
import androidx.compose.material3.CircularProgressIndicator
import androidx.compose.material3.Card
import androidx.compose.material3.CardDefaults
import androidx.compose.material3.FilterChip
import androidx.compose.material3.Icon
import androidx.compose.material3.LinearProgressIndicator
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.OutlinedButton
import androidx.compose.material3.SegmentedButton
import androidx.compose.material3.SegmentedButtonDefaults
import androidx.compose.material3.SingleChoiceSegmentedButtonRow
import androidx.compose.material3.Surface
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.derivedStateOf
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableIntStateOf
import androidx.compose.runtime.mutableLongStateOf
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.rememberCoroutineScope
import androidx.compose.runtime.saveable.rememberSaveable
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.graphicsLayer
import androidx.compose.ui.hapticfeedback.HapticFeedbackType
import androidx.compose.ui.platform.LocalHapticFeedback
import androidx.compose.ui.res.painterResource
import androidx.compose.ui.semantics.Role
import androidx.compose.ui.semantics.contentDescription
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.text.style.TextAlign
import androidx.compose.ui.text.style.TextOverflow
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp
import kotlinx.coroutines.launch
import uniffi.kotojp_core.QuizQuestion
import uniffi.kotojp_core.ReviewRating
import uniffi.kotojp_core.SchedulePreview
import vn.kotojp.app.KotoJpViewModel
import vn.kotojp.app.R
import vn.kotojp.app.UiState
import vn.kotojp.app.ui.components.LessonPickerSheet
import vn.kotojp.app.ui.theme.LocalKotoColors
import vn.kotojp.app.ui.theme.kotoCardBorder
import java.util.Locale

private val PRACTICE_MODES = listOf("Thẻ ghi nhớ", "Trắc nghiệm", "Gõ đáp án")
private val QUIZ_MODES = listOf(
    "meaning" to "Chọn nghĩa",
    "reading" to "Cách đọc",
    "listening" to "Nghe hiểu",
    "fill_blank" to "Điền câu"
)
private val OPTION_LETTERS = listOf("A", "B", "C", "D")

private data class RatingBtnSpec(
    val rating: ReviewRating,
    val title: String,
    val interval: String,
    val bg: Color,
    val fg: Color,
    val border: Color
)

@Composable
fun PracticeScreen(
    state: UiState,
    vm: KotoJpViewModel,
    onBackHome: () -> Unit,
    modifier: Modifier = Modifier,
    initialMode: Int = 0,
    navNonce: Int = 0
) {
    var mode by rememberSaveable(initialMode, navNonce) { mutableIntStateOf(if (initialMode == 1) 1 else 0) }

    Column(
        modifier = modifier
            .fillMaxSize()
            .padding(horizontal = 16.dp, vertical = 6.dp),
        verticalArrangement = Arrangement.spacedBy(10.dp)
    ) {
        SingleChoiceSegmentedButtonRow(modifier = Modifier.fillMaxWidth()) {
            PRACTICE_MODES.forEachIndexed { idx, label ->
                SegmentedButton(
                    selected = mode == idx,
                    onClick = { mode = idx },
                    shape = SegmentedButtonDefaults.itemShape(index = idx, count = PRACTICE_MODES.size),
                    icon = {
                        Icon(
                            painterResource(
                                when (idx) {
                                    0 -> R.drawable.ic_ui_layers
                                    1 -> R.drawable.ic_ui_quiz
                                    else -> R.drawable.ic_ui_keyboard
                                }
                            ),
                            contentDescription = null,
                            modifier = Modifier.size(16.dp)
                        )
                    },
                    label = {
                        Text(label, fontSize = 12.5.sp, maxLines = 1, softWrap = false, overflow = TextOverflow.Ellipsis)
                    }
                )
            }
        }

        when (mode) {
            1 -> QuizSubScreen(state, vm)
            2 -> TypingSubScreen(state, vm, onBackHome)
            else -> FlashcardSubScreen(state, vm, navNonce, onBackHome)
        }
    }
}

@Composable
private fun FlashcardSubScreen(
    state: UiState,
    vm: KotoJpViewModel,
    navNonce: Int,
    onBackHome: () -> Unit
) {
    val cards = state.dueCards
    var idx by remember(state.dueSessionId, navNonce) { mutableIntStateOf(0) }
    var flipped by remember(state.dueSessionId, navNonce) { mutableStateOf(false) }
    var sessionTotal by remember(state.dueSessionId, navNonce) { mutableIntStateOf(0) }
    var sessionCorrect by remember(state.dueSessionId, navNonce) { mutableIntStateOf(0) }
    var ratingHistory by remember(state.dueSessionId, navNonce) { mutableStateOf(emptyList<Boolean>()) }
    var cardShownAt by remember(state.dueSessionId, navNonce) { mutableLongStateOf(SystemClock.elapsedRealtime()) }
    var preview by remember { mutableStateOf<SchedulePreview?>(null) }
    var showLessonPicker by remember { mutableStateOf(false) }
    val haptic = LocalHapticFeedback.current
    val kotoColors = LocalKotoColors.current

    if (cards.isEmpty() || idx >= cards.size) {
        val summaryText = if (sessionTotal > 0) {
            val pct = (sessionCorrect * 100) / sessionTotal
            "Bạn vừa ôn $sessionTotal thẻ · Nhớ tốt $sessionCorrect/$sessionTotal ($pct%)"
        } else {
            "Bạn đã hoàn thành toàn bộ thẻ đến hạn trong hàng đợi này."
        }
        Box(modifier = Modifier.fillMaxSize(), contentAlignment = Alignment.Center) {
            Card(
                colors = CardDefaults.cardColors(containerColor = MaterialTheme.colorScheme.surface),
                border = kotoCardBorder(),
                shape = RoundedCornerShape(20.dp),
                modifier = Modifier.fillMaxWidth()
            ) {
                Column(
                    horizontalAlignment = Alignment.CenterHorizontally,
                    verticalArrangement = Arrangement.spacedBy(12.dp),
                    modifier = Modifier.padding(24.dp).fillMaxWidth()
                ) {
                    Surface(
                        shape = RoundedCornerShape(999.dp),
                        color = kotoColors.goodBg
                    ) {
                        Text(
                            "Hoàn thành phiên học!",
                            fontSize = 12.sp,
                            fontWeight = FontWeight.Bold,
                            color = kotoColors.goodFg,
                            modifier = Modifier.padding(horizontal = 12.dp, vertical = 4.dp)
                        )
                    }
                    Text(
                        "Tuyệt vời! Đã ôn hết hàng đợi",
                        fontWeight = FontWeight.Bold,
                        fontSize = 18.sp,
                        textAlign = TextAlign.Center
                    )
                    Text(
                        summaryText,
                        fontSize = 13.5.sp,
                        color = MaterialTheme.colorScheme.onSurfaceVariant,
                        textAlign = TextAlign.Center
                    )
                    Row(horizontalArrangement = Arrangement.spacedBy(10.dp)) {
                        OutlinedButton(
                            onClick = onBackHome,
                            modifier = Modifier.weight(1f).heightIn(min = 48.dp)
                        ) {
                            Text("Về Hôm nay", maxLines = 1, softWrap = false)
                        }
                        Button(
                            onClick = {
                                idx = 0; flipped = false; sessionTotal = 0; sessionCorrect = 0; ratingHistory = emptyList()
                                if (state.activeLessonFilter > 0) vm.loadLessonPracticeCards(state.activeLessonFilter)
                                else vm.loadDueCards(-1)
                            },
                            modifier = Modifier.weight(1f).heightIn(min = 48.dp)
                        ) {
                            Text(
                                if (state.activeLessonFilter > 0) "Ôn lại bài" else "Tải thêm",
                                maxLines = 1,
                                softWrap = false
                            )
                        }
                    }
                    if (state.canUndoReview && idx > 0) {
                        OutlinedButton(
                            onClick = {
                                vm.undoLastReview { ok ->
                                    if (ok) {
                                        idx = (idx - 1).coerceAtLeast(0)
                                        sessionTotal = (sessionTotal - 1).coerceAtLeast(0)
                                        val last = ratingHistory.lastOrNull()
                                        if (last != null) {
                                            ratingHistory = ratingHistory.dropLast(1)
                                            if (last) sessionCorrect = (sessionCorrect - 1).coerceAtLeast(0)
                                        }
                                        flipped = true
                                    }
                                }
                            },
                            modifier = Modifier.fillMaxWidth().heightIn(min = 44.dp)
                        ) {
                            Icon(painterResource(R.drawable.ic_ui_undo), contentDescription = null, modifier = Modifier.size(16.dp))
                            Spacer(Modifier.width(6.dp))
                            Text("Hoàn tác thẻ vừa chấm", maxLines = 1, softWrap = false)
                        }
                    }
                }
            }
        }
        return
    }

    val card = cards[idx]
    LaunchedEffect(card.id) {
        preview = vm.previewSchedule(card.id)
        cardShownAt = SystemClock.elapsedRealtime()
    }

    val flipAnim = animateFloatAsState(targetValue = if (flipped) 180f else 0f, label = "fcFlip")
    val showBack by remember { derivedStateOf { flipAnim.value > 90f } }
    val progressFrac = idx.toFloat() / cards.size.coerceAtLeast(1).toFloat()

    Column(modifier = Modifier.fillMaxSize(), verticalArrangement = Arrangement.spacedBy(10.dp)) {
        LinearProgressIndicator(
            progress = { progressFrac },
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
            FilterChip(
                selected = state.activeLessonFilter > 0,
                onClick = { showLessonPicker = true },
                label = {
                    Text(
                        "${idx + 1}/${cards.size} · " + if (state.activeLessonFilter > 0) "Bài ${state.activeLessonFilter}" else "Bài ${card.lesson}",
                        fontSize = 12.sp,
                        maxLines = 1,
                        softWrap = false
                    )
                },
                trailingIcon = {
                    Icon(
                        painterResource(R.drawable.ic_ui_chevron_down),
                        contentDescription = null,
                        modifier = Modifier.size(15.dp)
                    )
                }
            )
            Row(horizontalArrangement = Arrangement.spacedBy(4.dp)) {
                if (state.canUndoReview && idx > 0) {
                    OutlinedButton(
                        onClick = {
                            vm.undoLastReview { ok ->
                                if (ok) {
                                    idx = (idx - 1).coerceAtLeast(0)
                                    sessionTotal = (sessionTotal - 1).coerceAtLeast(0)
                                    val last = ratingHistory.lastOrNull()
                                    if (last != null) {
                                        ratingHistory = ratingHistory.dropLast(1)
                                        if (last) sessionCorrect = (sessionCorrect - 1).coerceAtLeast(0)
                                    }
                                    flipped = true
                                }
                            }
                        },
                        modifier = Modifier.heightIn(min = 40.dp),
                        contentPadding = PaddingValues(horizontal = 10.dp)
                    ) {
                        Icon(painterResource(R.drawable.ic_ui_undo), contentDescription = "Hoàn tác", modifier = Modifier.size(16.dp))
                    }
                }
                OutlinedButton(
                    onClick = {
                        vm.shuffleRemainingDueCards(idx)
                        flipped = false
                    },
                    modifier = Modifier.heightIn(min = 40.dp),
                    contentPadding = PaddingValues(horizontal = 10.dp)
                ) {
                    Icon(painterResource(R.drawable.ic_ui_shuffle), contentDescription = "Trộn thẻ", modifier = Modifier.size(16.dp))
                }
                OutlinedButton(
                    onClick = { vm.speak(card.hiragana.ifBlank { card.kanji }) },
                    modifier = Modifier.heightIn(min = 40.dp),
                    contentPadding = PaddingValues(horizontal = 10.dp)
                ) {
                    Icon(painterResource(R.drawable.ic_ui_speaker), contentDescription = "Nghe", modifier = Modifier.size(16.dp))
                    Spacer(Modifier.width(4.dp))
                    Text("Nghe", fontSize = 12.5.sp, maxLines = 1, softWrap = false)
                }
            }
        }

        // Flip card reading animation strictly in graphicsLayer + derivedStateOf
        Card(
            modifier = Modifier
                .fillMaxWidth()
                .weight(1f)
                .heightIn(min = 190.dp)
                .graphicsLayer {
                    rotationY = flipAnim.value
                    cameraDistance = 12f * density
                }
                .semantics {
                    contentDescription = if (showBack) "Mặt sau thẻ ghi nhớ: ${card.meaning}" else "Mặt trước thẻ ghi nhớ: ${card.kanji}. Chạm để lật đáp án."
                }
                .clickable(role = Role.Button) {
                    flipped = !flipped
                    haptic.performHapticFeedback(HapticFeedbackType.TextHandleMove)
                    if (flipped && state.autoSpeakOnFlip) vm.speak(card.hiragana.ifBlank { card.kanji })
                },
            shape = RoundedCornerShape(22.dp),
            border = if (flipped) BorderStroke(1.5.dp, MaterialTheme.colorScheme.primary) else kotoCardBorder(),
            colors = CardDefaults.cardColors(containerColor = MaterialTheme.colorScheme.surface)
        ) {
            Box(
                modifier = Modifier
                    .fillMaxSize()
                    .padding(20.dp),
                contentAlignment = Alignment.Center
            ) {
                if (!showBack) {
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
                                    "${card.wordType} · ${card.level}",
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
                            "Chạm vào thẻ để xem đáp án",
                            fontSize = 12.5.sp,
                            color = MaterialTheme.colorScheme.onSurfaceVariant
                        )
                    }
                } else {
                    val subParts = buildList {
                        if (state.showRomaji && card.romaji.isNotBlank()) add(card.romaji)
                        if (card.hanviet.isNotBlank()) add(card.hanviet)
                    }
                    Column(
                        modifier = Modifier
                            .graphicsLayer { rotationY = 180f }
                            .verticalScroll(rememberScrollState()),
                        horizontalAlignment = Alignment.CenterHorizontally
                    ) {
                        Text(
                            card.hiragana,
                            fontSize = 26.sp,
                            fontWeight = FontWeight.Bold,
                            color = kotoColors.accentText,
                            textAlign = TextAlign.Center
                        )
                        if (subParts.isNotEmpty()) {
                            Text(
                                subParts.joinToString(" · "),
                                fontSize = 13.sp,
                                color = MaterialTheme.colorScheme.onSurfaceVariant,
                                textAlign = TextAlign.Center
                            )
                        }
                        Spacer(Modifier.height(10.dp))
                        Text(
                            card.meaning,
                            fontSize = 20.sp,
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
                                    fontSize = 12.5.sp,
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
                                    modifier = Modifier.heightIn(min = 40.dp),
                                    contentPadding = PaddingValues(horizontal = 10.dp)
                                ) {
                                    Text("Đọc ví dụ", fontSize = 12.sp, maxLines = 1, softWrap = false)
                                }
                            }
                            OutlinedButton(
                                onClick = { vm.toggleFavorite(card.id) },
                                modifier = Modifier.heightIn(min = 40.dp),
                                contentPadding = PaddingValues(horizontal = 10.dp)
                            ) {
                                Icon(
                                    painterResource(if (card.isFavorite) R.drawable.ic_ui_star_filled else R.drawable.ic_ui_star),
                                    contentDescription = null,
                                    modifier = Modifier.size(14.dp)
                                )
                                Spacer(Modifier.width(4.dp))
                                Text(
                                    if (card.isFavorite) "Đã thích" else "Thích",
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
                    if (state.autoSpeakOnFlip) vm.speak(card.hiragana.ifBlank { card.kanji })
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
            val buttons = remember(p, kotoColors) {
                listOf(
                    RatingBtnSpec(ReviewRating.AGAIN, "Quên rồi", p?.againLabel ?: "1 phút", kotoColors.againBg, kotoColors.againFg, kotoColors.againColor),
                    RatingBtnSpec(ReviewRating.HARD, "Hơi khó", p?.hardLabel ?: "10 phút", kotoColors.hardBg, kotoColors.hardFg, kotoColors.hardColor),
                    RatingBtnSpec(ReviewRating.GOOD, "Nhớ tốt", p?.goodLabel ?: "1 ngày", kotoColors.goodBg, kotoColors.goodFg, kotoColors.goodColor),
                    RatingBtnSpec(ReviewRating.EASY, "Quá dễ", p?.easyLabel ?: "4 ngày", kotoColors.easyBg, kotoColors.easyFg, kotoColors.easyColor)
                )
            }
            // Responsive 2x2 grid prevents cramped text clipping on narrow phones!
            Column(verticalArrangement = Arrangement.spacedBy(8.dp)) {
                buttons.chunked(2).forEach { pair ->
                    Row(modifier = Modifier.fillMaxWidth(), horizontalArrangement = Arrangement.spacedBy(8.dp)) {
                        pair.forEach { spec ->
                            OutlinedButton(
                                onClick = {
                                    haptic.performHapticFeedback(HapticFeedbackType.LongPress)
                                    val elapsed = (SystemClock.elapsedRealtime() - cardShownAt).coerceIn(0L, 120_000L)
                                    val passed = spec.rating != ReviewRating.AGAIN
                                    vm.submitReview(card.id, spec.rating, elapsed)
                                    sessionTotal += 1
                                    if (passed) sessionCorrect += 1
                                    ratingHistory = ratingHistory + passed
                                    idx += 1
                                    flipped = false
                                },
                                modifier = Modifier
                                    .weight(1f)
                                    .heightIn(min = 54.dp),
                                contentPadding = PaddingValues(horizontal = 8.dp, vertical = 6.dp),
                                border = BorderStroke(1.5.dp, spec.border),
                                colors = ButtonDefaults.outlinedButtonColors(containerColor = spec.bg, contentColor = spec.fg),
                                shape = RoundedCornerShape(12.dp)
                            ) {
                                Column(horizontalAlignment = Alignment.CenterHorizontally) {
                                    Text(spec.title, fontSize = 13.5.sp, fontWeight = FontWeight.Bold, color = spec.fg, maxLines = 1, softWrap = false)
                                    Text(spec.interval, fontSize = 11.sp, fontWeight = FontWeight.SemiBold, color = spec.fg, maxLines = 1, softWrap = false)
                                }
                            }
                        }
                    }
                }
            }
        }
    }

    if (showLessonPicker) {
        LessonPickerSheet(
            lessons = state.lessons,
            selectedLesson = state.activeLessonFilter,
            onSelect = { lesson ->
                if (lesson > 0) vm.loadLessonPracticeCards(lesson) else vm.loadDueCards(-1)
            },
            onDismiss = { showLessonPicker = false }
        )
    }
}

@Composable
private fun QuizSubScreen(state: UiState, vm: KotoJpViewModel) {
    var mode by rememberSaveable { mutableStateOf("meaning") }
    var lessonFilter by rememberSaveable { mutableIntStateOf(-1) }
    var showLessonPicker by remember { mutableStateOf(false) }
    var loading by remember { mutableStateOf(true) }
    var questions by remember { mutableStateOf<List<QuizQuestion>>(emptyList()) }
    var idx by remember { mutableIntStateOf(0) }
    var score by remember { mutableIntStateOf(0) }
    var selectedIdx by remember { mutableIntStateOf(-1) }
    var questionShownAt by remember { mutableLongStateOf(SystemClock.elapsedRealtime()) }
    val scope = rememberCoroutineScope()
    val kotoColors = LocalKotoColors.current

    fun loadNewQuiz(targetLesson: Int, targetMode: String) {
        loading = true
        scope.launch {
            val loaded = vm.generateQuiz(targetLesson, targetMode, 10)
            questions = loaded
            idx = 0
            score = 0
            selectedIdx = -1
            questionShownAt = SystemClock.elapsedRealtime()
            loading = false
            if (targetMode == "listening" && loaded.isNotEmpty()) {
                vm.speak(loaded[0].prompt)
            }
        }
    }

    LaunchedEffect(mode, lessonFilter) {
        loadNewQuiz(lessonFilter, mode)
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
                label = { Text(if (lessonFilter == -1) "Tất cả bài học" else "Bài $lessonFilter", maxLines = 1, softWrap = false) },
                trailingIcon = {
                    Icon(
                        painterResource(R.drawable.ic_ui_chevron_down),
                        contentDescription = null,
                        modifier = Modifier.size(15.dp)
                    )
                }
            )
            QUIZ_MODES.forEach { (m, l) ->
                FilterChip(selected = mode == m, onClick = { mode = m }, label = { Text(l, maxLines = 1, softWrap = false) })
            }
        }

        if (loading) {
            Box(
                modifier = Modifier.fillMaxWidth().padding(vertical = 48.dp),
                contentAlignment = Alignment.Center
            ) {
                CircularProgressIndicator()
            }
            return@Column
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
                    modifier = Modifier.fillMaxWidth().padding(24.dp),
                    verticalArrangement = Arrangement.spacedBy(10.dp)
                ) {
                    if (questions.isEmpty()) {
                        Text("Chưa đủ câu hỏi cho chế độ này", fontSize = 16.sp, fontWeight = FontWeight.Bold, textAlign = TextAlign.Center)
                        Text("Hãy thử đổi sang bài học khác hoặc chọn 'Tất cả bài'.", fontSize = 13.sp, color = MaterialTheme.colorScheme.onSurfaceVariant, textAlign = TextAlign.Center)
                    } else {
                        val pct = (score * 100) / questions.size.coerceAtLeast(1)
                        Text("Hoàn thành Trắc nghiệm!", fontSize = 18.sp, fontWeight = FontWeight.Bold)
                        Text(
                            String.format(Locale.US, "Kết quả: %d / %d (%d%%)", score, questions.size, pct),
                            fontSize = 22.sp,
                            fontWeight = FontWeight.ExtraBold,
                            color = kotoColors.accentText
                        )
                    }
                    Button(
                        onClick = { loadNewQuiz(lessonFilter, mode) },
                        modifier = Modifier.fillMaxWidth().heightIn(min = 48.dp),
                        shape = RoundedCornerShape(12.dp)
                    ) { Text("Làm bộ mới") }
                }
            }
        } else {
            val answered = selectedIdx != -1
            val isLast = idx + 1 == questions.size
            LinearProgressIndicator(
                progress = { idx.toFloat() / questions.size.coerceAtLeast(1).toFloat() },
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
                Column(modifier = Modifier.padding(16.dp), verticalArrangement = Arrangement.spacedBy(12.dp)) {
                    Row(modifier = Modifier.fillMaxWidth(), horizontalArrangement = Arrangement.SpaceBetween) {
                        Text("Câu ${idx + 1}/${questions.size}", fontSize = 12.sp, color = MaterialTheme.colorScheme.onSurfaceVariant)
                        Text("Điểm: $score", fontSize = 12.sp, fontWeight = FontWeight.Bold, color = kotoColors.accentText)
                    }

                    if (mode == "listening") {
                        Text("Nghe phát âm và chọn nghĩa đúng:", fontSize = 16.sp, fontWeight = FontWeight.Bold)
                        Button(
                            onClick = { vm.speak(q.prompt) },
                            modifier = Modifier.heightIn(min = 48.dp),
                            shape = RoundedCornerShape(12.dp)
                        ) {
                            Icon(painterResource(R.drawable.ic_ui_speaker), contentDescription = null, modifier = Modifier.size(18.dp))
                            Spacer(Modifier.width(6.dp))
                            Text("Nghe lại")
                        }
                    } else {
                        Text(q.prompt, fontSize = 23.sp, fontWeight = FontWeight.Bold, lineHeight = 30.sp)
                        if (q.subPrompt.isNotBlank()) {
                            Text(q.subPrompt, fontSize = 13.sp, color = MaterialTheme.colorScheme.onSurfaceVariant)
                        }
                    }

                    q.options.forEachIndexed { oIdx, opt ->
                        val isCorrect = oIdx == q.correctIndex
                        val isChosen = oIdx == selectedIdx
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
                                    val elapsed = (SystemClock.elapsedRealtime() - questionShownAt).coerceIn(0L, 120_000L)
                                    vm.submitQuizAnswer(q.vocabId, isCorrect, elapsed)
                                }
                            },
                            modifier = Modifier.fillMaxWidth().heightIn(min = 48.dp),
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
                                    color = MaterialTheme.colorScheme.surface
                                ) {
                                    Text(
                                        text = OPTION_LETTERS.getOrElse(oIdx) { "${oIdx + 1}" },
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
                        val ok = selectedIdx == q.correctIndex
                        Surface(
                            shape = RoundedCornerShape(12.dp),
                            color = if (ok) kotoColors.goodBg else kotoColors.againBg,
                            modifier = Modifier.fillMaxWidth()
                        ) {
                            Text(
                                text = if (ok) "Chính xác!" else "Chưa đúng — Đáp án đúng: ${q.correctAnswer}",
                                fontSize = 13.5.sp,
                                fontWeight = FontWeight.Bold,
                                color = if (ok) kotoColors.goodFg else kotoColors.againFg,
                                modifier = Modifier.padding(12.dp)
                            )
                        }
                        Button(
                            onClick = {
                                val nextIdx = idx + 1
                                idx = nextIdx
                                selectedIdx = -1
                                questionShownAt = SystemClock.elapsedRealtime()
                                if (mode == "listening") {
                                    questions.getOrNull(nextIdx)?.let { vm.speak(it.prompt) }
                                }
                            },
                            modifier = Modifier.fillMaxWidth().heightIn(min = 48.dp),
                            shape = RoundedCornerShape(12.dp)
                        ) {
                            Text(if (isLast) "Xem kết quả" else "Câu tiếp theo")
                        }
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
private fun TypingSubScreen(
    state: UiState,
    vm: KotoJpViewModel,
    onBackHome: () -> Unit
) {
    val cards = state.dueCards
    var idx by remember(state.dueSessionId) { mutableIntStateOf(0) }
    var rawInput by remember(state.dueSessionId) { mutableStateOf("") }
    var submitted by remember(state.dueSessionId) { mutableStateOf(false) }
    var isCorrect by remember(state.dueSessionId) { mutableStateOf(false) }
    var total by remember(state.dueSessionId) { mutableIntStateOf(0) }
    var correct by remember(state.dueSessionId) { mutableIntStateOf(0) }
    var shownAt by remember(state.dueSessionId) { mutableLongStateOf(SystemClock.elapsedRealtime()) }
    var personalNote by remember { mutableStateOf("") }
    val kotoColors = LocalKotoColors.current

    if (cards.isEmpty() || idx >= cards.size) {
        Box(modifier = Modifier.fillMaxSize(), contentAlignment = Alignment.Center) {
            Card(
                colors = CardDefaults.cardColors(containerColor = MaterialTheme.colorScheme.surface),
                border = kotoCardBorder(),
                shape = RoundedCornerShape(20.dp),
                modifier = Modifier.fillMaxWidth()
            ) {
                Column(
                    modifier = Modifier.padding(24.dp).fillMaxWidth(),
                    horizontalAlignment = Alignment.CenterHorizontally,
                    verticalArrangement = Arrangement.spacedBy(12.dp)
                ) {
                    Text("Hoàn thành luyện gõ!", fontSize = 18.sp, fontWeight = FontWeight.Bold)
                    Text("Kết quả: $correct / $total thẻ đúng", fontSize = 14.sp, color = MaterialTheme.colorScheme.onSurfaceVariant)
                    Row(horizontalArrangement = Arrangement.spacedBy(8.dp)) {
                        OutlinedButton(onClick = onBackHome, modifier = Modifier.weight(1f)) { Text("Về Hôm nay") }
                        Button(onClick = { vm.loadDueCards(-1) }, modifier = Modifier.weight(1f)) { Text("Tải thêm") }
                    }
                }
            }
        }
        return
    }

    val card = cards[idx]
    val kanaPreview = remember(rawInput) { vm.convertRomajiToKana(rawInput) }
    LaunchedEffect(card.id) {
        shownAt = SystemClock.elapsedRealtime()
        personalNote = vm.getUserNote(card.id)
    }

    Column(
        modifier = Modifier.fillMaxSize().verticalScroll(rememberScrollState()),
        verticalArrangement = Arrangement.spacedBy(12.dp)
    ) {
        LinearProgressIndicator(
            progress = { idx.toFloat() / cards.size.coerceAtLeast(1).toFloat() },
            modifier = Modifier.fillMaxWidth().height(6.dp).clip(RoundedCornerShape(999.dp))
        )
        Card(
            colors = CardDefaults.cardColors(containerColor = MaterialTheme.colorScheme.surface),
            border = kotoCardBorder(),
            shape = RoundedCornerShape(20.dp),
            modifier = Modifier.fillMaxWidth()
        ) {
            Column(
                modifier = Modifier.padding(20.dp).fillMaxWidth(),
                horizontalAlignment = Alignment.CenterHorizontally,
                verticalArrangement = Arrangement.spacedBy(10.dp)
            ) {
                Text("${idx + 1}/${cards.size} · ${if (card.lesson == 0) "Từ của tôi" else "Bài ${card.lesson}"}", fontSize = 12.sp, color = MaterialTheme.colorScheme.onSurfaceVariant)
                Text(card.kanji, fontSize = 38.sp, fontWeight = FontWeight.ExtraBold, textAlign = TextAlign.Center)
                Text(card.meaning, fontSize = 15.sp, color = MaterialTheme.colorScheme.onSurfaceVariant, textAlign = TextAlign.Center)

                androidx.compose.material3.OutlinedTextField(
                    value = rawInput,
                    onValueChange = { if (!submitted) rawInput = it },
                    placeholder = { Text("Gõ Romaji (vd: senkyo → せんきょ)") },
                    singleLine = true,
                    modifier = Modifier.fillMaxWidth()
                )
                Text(
                    text = if (kanaPreview.isBlank()) "Tự động chuyển sang Hiragana khi gõ" else "Hiragana: $kanaPreview",
                    fontSize = 14.sp,
                    fontWeight = FontWeight.Bold,
                    color = kotoColors.accentText
                )

                if (submitted) {
                    Surface(
                        color = if (isCorrect) kotoColors.goodBg else kotoColors.againBg,
                        shape = RoundedCornerShape(12.dp),
                        modifier = Modifier.fillMaxWidth()
                    ) {
                        Column(modifier = Modifier.padding(12.dp), verticalArrangement = Arrangement.spacedBy(4.dp)) {
                            Text(
                                text = if (isCorrect) "Chính xác! ${card.hiragana} (${card.romaji})"
                                else "Chưa đúng — Đáp án: ${card.hiragana} (${card.romaji})",
                                fontSize = 13.5.sp,
                                fontWeight = FontWeight.Bold,
                                color = if (isCorrect) kotoColors.goodFg else kotoColors.againFg
                            )
                            val tip = personalNote.ifBlank { card.note }
                            if (tip.isNotBlank()) {
                                Text("Ghi chú: $tip", fontSize = 12.sp, color = if (isCorrect) kotoColors.goodFg else kotoColors.againFg)
                            }
                        }
                    }
                    Button(
                        onClick = {
                            idx += 1
                            rawInput = ""
                            submitted = false
                            isCorrect = false
                        },
                        modifier = Modifier.fillMaxWidth().heightIn(min = 48.dp)
                    ) { Text("Thẻ tiếp theo") }
                } else {
                    Button(
                        onClick = {
                            val target = card.hiragana.substringBefore('/').trim()
                            val ok = kanaPreview.trim() == target || rawInput.trim() == card.kanji.trim() || rawInput.trim() == target
                            if (rawInput.isNotBlank()) {
                                submitted = true
                                isCorrect = ok
                                total += 1
                                if (ok) correct += 1
                                val elapsed = (SystemClock.elapsedRealtime() - shownAt).coerceIn(0L, 120_000L)
                                vm.submitReview(card.id, if (ok) ReviewRating.GOOD else ReviewRating.AGAIN, elapsed)
                                vm.speak(card.hiragana.ifBlank { card.kanji })
                            }
                        },
                        modifier = Modifier.fillMaxWidth().heightIn(min = 48.dp)
                    ) { Text("Kiểm tra đáp án") }
                }
            }
        }
    }
}
