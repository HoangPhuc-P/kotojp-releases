package vn.kotojp.app.ui.screens

import androidx.compose.foundation.BorderStroke
import androidx.compose.foundation.background
import androidx.compose.foundation.clickable
import androidx.compose.foundation.horizontalScroll
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.ExperimentalLayoutApi
import androidx.compose.foundation.layout.FlowRow
import androidx.compose.foundation.layout.PaddingValues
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
import androidx.compose.foundation.verticalScroll
import androidx.compose.material3.Button
import androidx.compose.material3.Card
import androidx.compose.material3.CardDefaults
import androidx.compose.material3.ExperimentalMaterial3Api
import androidx.compose.material3.FilterChip
import androidx.compose.material3.HorizontalDivider
import androidx.compose.material3.Icon
import androidx.compose.material3.IconButton
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.ModalBottomSheet
import androidx.compose.material3.OutlinedButton
import androidx.compose.material3.OutlinedTextField
import androidx.compose.material3.SegmentedButton
import androidx.compose.material3.SegmentedButtonDefaults
import androidx.compose.material3.SingleChoiceSegmentedButtonRow
import androidx.compose.material3.Surface
import androidx.compose.material3.Text
import androidx.compose.material3.rememberModalBottomSheetState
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
import androidx.compose.ui.res.painterResource
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.text.style.TextAlign
import androidx.compose.ui.text.style.TextOverflow
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp
import vn.kotojp.app.KotoJpViewModel
import vn.kotojp.app.R
import vn.kotojp.app.UiState
import vn.kotojp.app.ui.components.FuriganaText
import vn.kotojp.app.ui.components.KanjiDrawCanvas
import vn.kotojp.app.ui.components.LessonPickerSheet
import vn.kotojp.app.ui.components.PitchAccentChart
import vn.kotojp.app.ui.theme.kotoCardBorder
import kotlinx.coroutines.launch
import uniffi.kotojp_core.ConjugationItem
import uniffi.kotojp_core.HandwritingCandidate
import uniffi.kotojp_core.PitchMora
import uniffi.kotojp_core.RubySegment
import uniffi.kotojp_core.StrokePoint
import uniffi.kotojp_core.VocabEntry

@OptIn(ExperimentalMaterial3Api::class, ExperimentalLayoutApi::class)
@Composable
fun DictionaryScreen(
    state: UiState,
    vm: KotoJpViewModel,
    initialQuery: String = "",
    initialLesson: Int = -1,
    openHandwritingOnStart: Boolean = false,
    navNonce: Int = 0
) {
    var mode by remember { mutableIntStateOf(0) } // 0=Vocab, 1=Confusables, 2=Assistant
    var query by remember { mutableStateOf(initialQuery) }
    var lessonFilter by remember { mutableIntStateOf(initialLesson) }
    var statusFilter by remember { mutableIntStateOf(0) }
    var selectedVocabSnapshot by remember { mutableStateOf<VocabEntry?>(null) }
    var showHandwriting by remember { mutableStateOf(openHandwritingOnStart) }
    var showLessonPicker by remember { mutableStateOf(false) }

    LaunchedEffect(navNonce) {
        if (navNonce > 0) {
            mode = 0
            query = initialQuery
            lessonFilter = initialLesson
            if (openHandwritingOnStart) showHandwriting = true
            vm.searchVocab(initialQuery, initialLesson, statusFilter)
        }
    }

    Column(
        modifier = Modifier
            .fillMaxSize()
            .padding(horizontal = 16.dp, vertical = 6.dp),
        verticalArrangement = Arrangement.spacedBy(8.dp)
    ) {
        // 3-mode Segmented Control with anti-wrap protection
        val modeLabels = listOf("Từ điển", "Dễ nhầm", "Hỏi nhanh")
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

        if (mode == 0) {
            OutlinedTextField(
                value = query,
                onValueChange = {
                    query = it
                    vm.searchVocab(it, lessonFilter, statusFilter)
                },
                modifier = Modifier.fillMaxWidth(),
                placeholder = {
                    Text(
                        "Tìm Kanji, Kana, Romaji, Hán Việt...",
                        fontSize = 13.sp,
                        maxLines = 1,
                        overflow = TextOverflow.Ellipsis
                    )
                },
                singleLine = true,
                shape = RoundedCornerShape(14.dp),
                trailingIcon = {
                    Row(verticalAlignment = Alignment.CenterVertically) {
                        if (query.isNotEmpty()) {
                            IconButton(onClick = {
                                query = ""
                                vm.searchVocab("", lessonFilter, statusFilter)
                            }) {
                                Icon(
                                    painterResource(R.drawable.ic_ui_close),
                                    contentDescription = "Xóa từ khóa",
                                    modifier = Modifier.size(18.dp)
                                )
                            }
                        }
                        IconButton(onClick = { showHandwriting = true }) {
                            Icon(
                                painterResource(R.drawable.ic_ui_pen),
                                contentDescription = "Vẽ tay Kanji",
                                modifier = Modifier.size(20.dp),
                                tint = MaterialTheme.colorScheme.primary
                            )
                        }
                    }
                }
            )

            Row(
                modifier = Modifier
                    .fillMaxWidth()
                    .horizontalScroll(rememberScrollState()),
                horizontalArrangement = Arrangement.spacedBy(6.dp),
                verticalAlignment = Alignment.CenterVertically
            ) {
                FilterChip(
                    selected = lessonFilter != -1,
                    onClick = { showLessonPicker = true },
                    label = {
                        Text(
                            if (lessonFilter == -1) "Bài: Tất cả ▾" else "Bài $lessonFilter ▾",
                            maxLines = 1,
                            softWrap = false
                        )
                    }
                )
                FilterChip(
                    selected = state.showRomaji,
                    onClick = { vm.toggleShowRomaji() },
                    label = { Text("Romaji", maxLines = 1, softWrap = false) }
                )
                listOf("Tất cả" to 0, "Yêu thích" to 1, "Cần ôn" to 2, "Đã thuộc" to 3).forEach { (lbl, sf) ->
                    FilterChip(
                        selected = statusFilter == sf,
                        onClick = {
                            statusFilter = sf
                            vm.searchVocab(query, lessonFilter, sf)
                        },
                        label = { Text(lbl, maxLines = 1, softWrap = false) }
                    )
                }
            }

            if (state.vocabResults.isEmpty()) {
                Box(
                    modifier = Modifier
                        .fillMaxWidth()
                        .weight(1f),
                    contentAlignment = Alignment.Center
                ) {
                    Column(
                        horizontalAlignment = Alignment.CenterHorizontally,
                        verticalArrangement = Arrangement.spacedBy(8.dp)
                    ) {
                        Text(
                            "Không tìm thấy từ vựng phù hợp",
                            color = MaterialTheme.colorScheme.onSurfaceVariant,
                            fontSize = 14.sp
                        )
                        if (query.isNotBlank() || lessonFilter != -1 || statusFilter != 0) {
                            OutlinedButton(onClick = {
                                query = ""
                                lessonFilter = -1
                                statusFilter = 0
                                vm.searchVocab("", -1, 0)
                            }) {
                                Text("Đặt lại bộ lọc")
                            }
                        }
                    }
                }
            } else {
                LazyColumn(
                    modifier = Modifier.weight(1f),
                    verticalArrangement = Arrangement.spacedBy(8.dp),
                    contentPadding = PaddingValues(bottom = 12.dp)
                ) {
                    items(state.vocabResults, key = { it.id }) { v ->
                        Card(
                            modifier = Modifier
                                .fillMaxWidth()
                                .clickable { selectedVocabSnapshot = v },
                            colors = CardDefaults.cardColors(containerColor = MaterialTheme.colorScheme.surface),
                            border = kotoCardBorder(),
                            shape = RoundedCornerShape(14.dp)
                        ) {
                            Column(
                                modifier = Modifier.padding(14.dp),
                                verticalArrangement = Arrangement.spacedBy(4.dp)
                            ) {
                                Row(
                                    modifier = Modifier.fillMaxWidth(),
                                    horizontalArrangement = Arrangement.SpaceBetween,
                                    verticalAlignment = Alignment.CenterVertically
                                ) {
                                    Text(
                                        text = v.kanji,
                                        fontSize = 18.sp,
                                        fontWeight = FontWeight.Bold,
                                        maxLines = 2,
                                        overflow = TextOverflow.Ellipsis,
                                        modifier = Modifier
                                            .weight(1f)
                                            .padding(end = 8.dp)
                                    )
                                    Row(
                                        horizontalArrangement = Arrangement.spacedBy(6.dp),
                                        verticalAlignment = Alignment.CenterVertically
                                    ) {
                                        if (v.isFavorite) {
                                            Text("★", color = MaterialTheme.colorScheme.secondary, fontSize = 13.sp)
                                        }
                                        if (v.isMastered) {
                                            Text("✓", color = MaterialTheme.colorScheme.primary, fontWeight = FontWeight.Bold, fontSize = 13.sp)
                                        }
                                        Surface(
                                            shape = RoundedCornerShape(999.dp),
                                            color = MaterialTheme.colorScheme.surfaceVariant
                                        ) {
                                            Text(
                                                "Bài ${v.lesson}",
                                                fontSize = 10.sp,
                                                color = MaterialTheme.colorScheme.onSurfaceVariant,
                                                modifier = Modifier.padding(horizontal = 7.dp, vertical = 2.dp)
                                            )
                                        }
                                    }
                                }
                                if (v.hiragana.isNotBlank() && v.hiragana != v.kanji) {
                                    Text(
                                        v.hiragana,
                                        fontSize = 13.sp,
                                        color = MaterialTheme.colorScheme.primary,
                                        maxLines = 1,
                                        overflow = TextOverflow.Ellipsis
                                    )
                                }
                                Text(
                                    v.meaning,
                                    fontSize = 13.sp,
                                    color = MaterialTheme.colorScheme.onSurfaceVariant,
                                    maxLines = 2,
                                    overflow = TextOverflow.Ellipsis
                                )
                            }
                        }
                    }
                }
            }
        } else if (mode == 1) {
            var pairQuery by remember { mutableStateOf("") }
            OutlinedTextField(
                value = pairQuery,
                onValueChange = {
                    pairQuery = it
                    vm.filterPairs(it)
                },
                modifier = Modifier.fillMaxWidth(),
                placeholder = { Text("Lọc cặp từ dễ nhầm...") },
                singleLine = true,
                shape = RoundedCornerShape(14.dp)
            )
            LazyColumn(
                modifier = Modifier.weight(1f),
                verticalArrangement = Arrangement.spacedBy(10.dp),
                contentPadding = PaddingValues(bottom = 12.dp)
            ) {
                items(state.confusablePairs, key = { it.id }) { p ->
                    Card(
                        colors = CardDefaults.cardColors(containerColor = MaterialTheme.colorScheme.surface),
                        border = kotoCardBorder(),
                        shape = RoundedCornerShape(16.dp)
                    ) {
                        Column(modifier = Modifier.padding(14.dp), verticalArrangement = Arrangement.spacedBy(8.dp)) {
                            Text(p.title, fontWeight = FontWeight.Bold, fontSize = 15.sp)

                            ConfusableWordBlock(
                                kanji = p.wordAKanji,
                                reading = p.wordAReading,
                                summary = p.wordASummary,
                                onSpeak = { vm.speak(p.wordAReading.ifBlank { p.wordAKanji }) }
                            )
                            ConfusableWordBlock(
                                kanji = p.wordBKanji,
                                reading = p.wordBReading,
                                summary = p.wordBSummary,
                                onSpeak = { vm.speak(p.wordBReading.ifBlank { p.wordBKanji }) }
                            )

                            Box(
                                modifier = Modifier
                                    .fillMaxWidth()
                                    .clip(RoundedCornerShape(10.dp))
                                    .background(MaterialTheme.colorScheme.primaryContainer)
                                    .padding(10.dp)
                            ) {
                                Text(
                                    "Mẹo: ${p.tip}",
                                    fontSize = 12.sp,
                                    color = MaterialTheme.colorScheme.onPrimaryContainer
                                )
                            }
                        }
                    }
                }
            }
        } else {
            var askQ by remember { mutableStateOf("") }
            var replyText by remember {
                mutableStateOf("Chọn câu gợi ý bên trên hoặc gõ câu hỏi của bạn để xem giải thích chi tiết.")
            }
            val scope = rememberCoroutineScope()
            val quickPrompts = listOf(
                "Phân biệt 教師 và 先生",
                "Bài 18 có từ gì?",
                "Động từ nhóm 1"
            )

            Column(
                modifier = Modifier.fillMaxWidth(),
                verticalArrangement = Arrangement.spacedBy(8.dp)
            ) {
                Row(
                    modifier = Modifier
                        .fillMaxWidth()
                        .horizontalScroll(rememberScrollState()),
                    horizontalArrangement = Arrangement.spacedBy(6.dp)
                ) {
                    quickPrompts.forEach { sample ->
                        FilterChip(
                            selected = askQ == sample,
                            onClick = {
                                askQ = sample
                                scope.launch { replyText = vm.askAssistant(sample).answer }
                            },
                            label = { Text(sample, fontSize = 12.sp, maxLines = 1, softWrap = false) }
                        )
                    }
                }
                OutlinedTextField(
                    value = askQ,
                    onValueChange = { askQ = it },
                    modifier = Modifier.fillMaxWidth(),
                    placeholder = { Text("Nhập câu hỏi tra cứu...") },
                    singleLine = true,
                    shape = RoundedCornerShape(14.dp)
                )
                Button(
                    onClick = {
                        if (askQ.isNotBlank()) {
                            scope.launch { replyText = vm.askAssistant(askQ).answer }
                        }
                    },
                    modifier = Modifier
                        .fillMaxWidth()
                        .heightIn(min = 46.dp),
                    shape = RoundedCornerShape(12.dp)
                ) {
                    Text("Tra cứu")
                }
            }
            Card(
                modifier = Modifier
                    .fillMaxWidth()
                    .weight(1f)
                    .heightIn(min = 140.dp),
                colors = CardDefaults.cardColors(containerColor = MaterialTheme.colorScheme.surface),
                border = kotoCardBorder(),
                shape = RoundedCornerShape(16.dp)
            ) {
                Text(
                    text = replyText,
                    modifier = Modifier
                        .fillMaxSize()
                        .verticalScroll(rememberScrollState())
                        .padding(16.dp),
                    fontSize = 13.sp,
                    lineHeight = 20.sp
                )
            }
        }
    }

    if (showLessonPicker) {
        LessonPickerSheet(
            lessons = state.lessons,
            selectedLesson = lessonFilter,
            onSelect = { lesson ->
                lessonFilter = lesson
                vm.searchVocab(query, lesson, statusFilter)
            },
            onDismiss = { showLessonPicker = false }
        )
    }

    // Detail Bottom Sheet (reads live VocabEntry so Favorite/Mastered update immediately)
    selectedVocabSnapshot?.let { snap ->
        val v = state.vocabResults.find { it.id == snap.id } ?: snap
        var details by remember { mutableStateOf<Triple<List<RubySegment>, List<PitchMora>, List<ConjugationItem>>?>(null) }
        LaunchedEffect(v.id) { details = vm.getWordDetails(v) }
        val sheetState = rememberModalBottomSheetState(skipPartiallyExpanded = true)

        ModalBottomSheet(
            onDismissRequest = { selectedVocabSnapshot = null },
            sheetState = sheetState
        ) {
            Column(
                modifier = Modifier
                    .fillMaxWidth()
                    .navigationBarsPadding()
                    .verticalScroll(rememberScrollState())
                    .padding(horizontal = 20.dp, vertical = 6.dp),
                verticalArrangement = Arrangement.spacedBy(10.dp)
            ) {
                FlowRow(
                    horizontalArrangement = Arrangement.spacedBy(6.dp),
                    verticalArrangement = Arrangement.spacedBy(6.dp)
                ) {
                    DetailTag("Bài ${v.lesson}")
                    DetailTag(v.level)
                    if (v.wordType.isNotBlank()) DetailTag(v.wordType)
                }

                details?.let { (rubies, pitch, conj) ->
                    FuriganaText(rubies, fontSizeSp = 30f)
                    if (state.showRomaji && v.romaji.isNotBlank()) {
                        Text(
                            "${v.romaji} · ${v.hanviet}",
                            fontSize = 13.sp,
                            color = MaterialTheme.colorScheme.onSurfaceVariant
                        )
                    } else if (v.hanviet.isNotBlank()) {
                        Text(
                            v.hanviet,
                            fontSize = 13.sp,
                            color = MaterialTheme.colorScheme.onSurfaceVariant
                        )
                    }
                    Text(v.meaning, fontSize = 18.sp, fontWeight = FontWeight.Bold)

                    // 2x2 action buttons with anti-wrap labels
                    Row(modifier = Modifier.fillMaxWidth(), horizontalArrangement = Arrangement.spacedBy(8.dp)) {
                        OutlinedButton(
                            onClick = { vm.speak(v.hiragana.ifBlank { v.kanji }, slow = false) },
                            modifier = Modifier
                                .weight(1f)
                                .heightIn(min = 42.dp),
                            contentPadding = PaddingValues(horizontal = 8.dp, vertical = 8.dp)
                        ) {
                            Icon(painterResource(R.drawable.ic_ui_speaker), contentDescription = null, modifier = Modifier.size(15.dp))
                            Spacer(Modifier.width(5.dp))
                            Text("Nghe", fontSize = 12.5.sp, maxLines = 1, softWrap = false, overflow = TextOverflow.Ellipsis)
                        }
                        OutlinedButton(
                            onClick = { vm.speak(v.hiragana.ifBlank { v.kanji }, slow = true) },
                            modifier = Modifier
                                .weight(1f)
                                .heightIn(min = 42.dp),
                            contentPadding = PaddingValues(horizontal = 8.dp, vertical = 8.dp)
                        ) {
                            Icon(painterResource(R.drawable.ic_ui_speaker), contentDescription = null, modifier = Modifier.size(15.dp))
                            Spacer(Modifier.width(5.dp))
                            Text("Đọc chậm", fontSize = 12.5.sp, maxLines = 1, softWrap = false, overflow = TextOverflow.Ellipsis)
                        }
                    }
                    Row(modifier = Modifier.fillMaxWidth(), horizontalArrangement = Arrangement.spacedBy(8.dp)) {
                        OutlinedButton(
                            onClick = { vm.toggleFavorite(v.id) },
                            modifier = Modifier
                                .weight(1f)
                                .heightIn(min = 42.dp),
                            contentPadding = PaddingValues(horizontal = 8.dp, vertical = 8.dp)
                        ) {
                            Text(
                                if (v.isFavorite) "★ Đã thích" else "☆ Yêu thích",
                                fontSize = 12.5.sp,
                                maxLines = 1,
                                softWrap = false,
                                overflow = TextOverflow.Ellipsis
                            )
                        }
                        if (v.isMastered) {
                            Button(
                                onClick = { vm.toggleMastered(v.id) },
                                modifier = Modifier
                                    .weight(1f)
                                    .heightIn(min = 42.dp),
                                contentPadding = PaddingValues(horizontal = 8.dp, vertical = 8.dp)
                            ) {
                                Text("✓ Đã thuộc", fontSize = 12.5.sp, maxLines = 1, softWrap = false, overflow = TextOverflow.Ellipsis)
                            }
                        } else {
                            OutlinedButton(
                                onClick = { vm.toggleMastered(v.id) },
                                modifier = Modifier
                                    .weight(1f)
                                    .heightIn(min = 42.dp),
                                contentPadding = PaddingValues(horizontal = 8.dp, vertical = 8.dp)
                            ) {
                                Text("✓ Thuộc", fontSize = 12.5.sp, maxLines = 1, softWrap = false, overflow = TextOverflow.Ellipsis)
                            }
                        }
                    }

                    if (pitch.isNotEmpty()) {
                        Text(
                            "Trọng âm (chấm cao = lên giọng, chấm hồng = điểm hạ giọng):",
                            fontSize = 11.5.sp,
                            color = MaterialTheme.colorScheme.onSurfaceVariant
                        )
                        PitchAccentChart(pitch)
                    }

                    if (v.exampleJp.isNotBlank()) {
                        Card(colors = CardDefaults.cardColors(containerColor = MaterialTheme.colorScheme.surfaceVariant)) {
                            Column(
                                modifier = Modifier.padding(12.dp),
                                verticalArrangement = Arrangement.spacedBy(4.dp)
                            ) {
                                Row(
                                    modifier = Modifier.fillMaxWidth(),
                                    horizontalArrangement = Arrangement.SpaceBetween,
                                    verticalAlignment = Alignment.CenterVertically
                                ) {
                                    Text(
                                        "VÍ DỤ MINH HỌA",
                                        fontSize = 11.sp,
                                        fontWeight = FontWeight.Bold,
                                        color = MaterialTheme.colorScheme.primary
                                    )
                                    OutlinedButton(
                                        onClick = { vm.speak(v.exampleJp, slow = false) },
                                        contentPadding = PaddingValues(horizontal = 10.dp, vertical = 4.dp)
                                    ) {
                                        Icon(painterResource(R.drawable.ic_ui_speaker), contentDescription = null, modifier = Modifier.size(14.dp))
                                        Spacer(Modifier.width(4.dp))
                                        Text("Đọc câu", fontSize = 12.sp, maxLines = 1, softWrap = false)
                                    }
                                }
                                Text(v.exampleJp, fontWeight = FontWeight.SemiBold, fontSize = 15.sp)
                                if (v.exampleRomaji.isNotBlank()) {
                                    Text(v.exampleRomaji, fontSize = 12.sp, color = MaterialTheme.colorScheme.onSurfaceVariant)
                                }
                                if (v.exampleVi.isNotBlank()) {
                                    Text(v.exampleVi, fontSize = 13.sp)
                                }
                            }
                        }
                    }

                    if (v.note.isNotBlank()) {
                        Box(
                            modifier = Modifier
                                .fillMaxWidth()
                                .clip(RoundedCornerShape(10.dp))
                                .background(MaterialTheme.colorScheme.primaryContainer)
                                .padding(12.dp)
                        ) {
                            Text(
                                "Mẹo ghi nhớ: ${v.note}",
                                fontSize = 13.sp,
                                color = MaterialTheme.colorScheme.onPrimaryContainer
                            )
                        }
                    }

                    if (conj.isNotEmpty()) {
                        Text("Bảng chia ${conj.size} thể ngữ pháp", fontWeight = FontWeight.Bold, fontSize = 14.sp)
                        conj.forEach { c ->
                            Column(modifier = Modifier.fillMaxWidth()) {
                                Row(
                                    modifier = Modifier.fillMaxWidth(),
                                    horizontalArrangement = Arrangement.SpaceBetween,
                                    verticalAlignment = Alignment.Top
                                ) {
                                    Text(
                                        "${c.name} (${c.labelJp})",
                                        fontSize = 12.sp,
                                        color = MaterialTheme.colorScheme.onSurfaceVariant,
                                        modifier = Modifier
                                            .weight(0.45f)
                                            .padding(end = 8.dp)
                                    )
                                    Text(
                                        "${c.form} · ${c.reading}",
                                        fontSize = 13.sp,
                                        fontWeight = FontWeight.SemiBold,
                                        textAlign = TextAlign.End,
                                        modifier = Modifier.weight(0.55f)
                                    )
                                }
                                if (c.note.isNotBlank()) {
                                    Text(c.note, fontSize = 11.sp, color = MaterialTheme.colorScheme.onSurfaceVariant)
                                }
                                HorizontalDivider(modifier = Modifier.padding(top = 6.dp))
                            }
                        }
                    }
                }
                Spacer(Modifier.height(16.dp))
            }
        }
    }

    // Handwriting Modal (scrollable for short screens)
    if (showHandwriting) {
        val strokes = remember { mutableStateListOf<List<StrokePoint>>() }
        var cands by remember { mutableStateOf<List<HandwritingCandidate>>(emptyList()) }
        val scope = rememberCoroutineScope()
        val hwSheetState = rememberModalBottomSheetState(skipPartiallyExpanded = true)
        ModalBottomSheet(
            onDismissRequest = { showHandwriting = false },
            sheetState = hwSheetState
        ) {
            Column(
                modifier = Modifier
                    .fillMaxWidth()
                    .navigationBarsPadding()
                    .verticalScroll(rememberScrollState())
                    .padding(16.dp),
                horizontalAlignment = Alignment.CenterHorizontally,
                verticalArrangement = Arrangement.spacedBy(10.dp)
            ) {
                Text("Vẽ tay tra cứu Kanji", fontWeight = FontWeight.Bold, fontSize = 16.sp)
                KanjiDrawCanvas(
                    strokes = strokes,
                    onAddStroke = { s ->
                        strokes.add(s)
                        scope.launch { cands = vm.recognizeHandwriting(strokes.toList()) }
                    }
                )
                Row(horizontalArrangement = Arrangement.spacedBy(8.dp)) {
                    OutlinedButton(onClick = {
                        if (strokes.isNotEmpty()) strokes.removeAt(strokes.lastIndex)
                        scope.launch { cands = vm.recognizeHandwriting(strokes.toList()) }
                    }) { Text("Hoàn tác") }
                    OutlinedButton(onClick = {
                        strokes.clear()
                        cands = emptyList()
                    }) { Text("Xóa") }
                }
                if (cands.isNotEmpty()) {
                    Row(
                        modifier = Modifier.horizontalScroll(rememberScrollState()),
                        horizontalArrangement = Arrangement.spacedBy(8.dp)
                    ) {
                        cands.take(6).forEach { c ->
                            Button(onClick = {
                                query = c.kanji
                                mode = 0
                                vm.searchVocab(c.kanji, lessonFilter, statusFilter)
                                showHandwriting = false
                            }) { Text(c.kanji, fontSize = 20.sp) }
                        }
                    }
                } else {
                    Text(
                        "Vẽ từng nét vào ô vuông để nhận diện Kanji",
                        fontSize = 12.sp,
                        color = MaterialTheme.colorScheme.onSurfaceVariant
                    )
                }
                Spacer(Modifier.height(12.dp))
            }
        }
    }
}

@Composable
private fun ConfusableWordBlock(
    kanji: String,
    reading: String,
    summary: String,
    onSpeak: () -> Unit
) {
    Surface(
        shape = RoundedCornerShape(10.dp),
        color = MaterialTheme.colorScheme.surfaceVariant,
        border = BorderStroke(1.dp, MaterialTheme.colorScheme.outlineVariant),
        modifier = Modifier.fillMaxWidth()
    ) {
        Row(
            modifier = Modifier.padding(horizontal = 10.dp, vertical = 8.dp),
            verticalAlignment = Alignment.CenterVertically
        ) {
            Column(modifier = Modifier.weight(1f)) {
                Text("$kanji ($reading)", fontWeight = FontWeight.Bold, fontSize = 14.sp)
                Text(summary, fontSize = 12.5.sp, color = MaterialTheme.colorScheme.onSurfaceVariant)
            }
            IconButton(onClick = onSpeak) {
                Icon(
                    painterResource(R.drawable.ic_ui_speaker),
                    contentDescription = "Nghe phát âm",
                    modifier = Modifier.size(18.dp),
                    tint = MaterialTheme.colorScheme.primary
                )
            }
        }
    }
}

@Composable
private fun DetailTag(text: String) {
    Surface(
        shape = RoundedCornerShape(999.dp),
        color = MaterialTheme.colorScheme.secondaryContainer
    ) {
        Text(
            text = text,
            fontSize = 11.sp,
            fontWeight = FontWeight.SemiBold,
            color = MaterialTheme.colorScheme.onSecondaryContainer,
            modifier = Modifier.padding(horizontal = 10.dp, vertical = 3.dp)
        )
    }
}
