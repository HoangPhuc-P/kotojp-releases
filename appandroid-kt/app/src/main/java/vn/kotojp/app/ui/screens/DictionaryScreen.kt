package vn.kotojp.app.ui.screens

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
import androidx.compose.foundation.lazy.rememberLazyListState
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.foundation.text.KeyboardActions
import androidx.compose.foundation.text.KeyboardOptions
import androidx.compose.foundation.verticalScroll
import androidx.compose.material3.Button
import androidx.compose.material3.Card
import androidx.compose.material3.CardDefaults
import androidx.compose.material3.ExperimentalMaterial3Api
import androidx.compose.material3.FilterChip
import androidx.compose.material3.Icon
import androidx.compose.material3.IconButton
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.ModalBottomSheet
import androidx.compose.material3.OutlinedButton
import androidx.compose.material3.OutlinedTextField
import androidx.compose.material3.Surface
import androidx.compose.material3.Text
import androidx.compose.material3.TextButton
import androidx.compose.material3.rememberModalBottomSheetState
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableIntStateOf
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.saveable.rememberSaveable
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.platform.LocalFocusManager
import androidx.compose.ui.res.painterResource
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.text.input.ImeAction
import androidx.compose.ui.text.style.TextOverflow
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp
import uniffi.kotojp_core.RubySegment
import uniffi.kotojp_core.VocabEntry
import vn.kotojp.app.KotoJpViewModel
import vn.kotojp.app.R
import vn.kotojp.app.UiState
import vn.kotojp.app.ui.components.FuriganaText
import vn.kotojp.app.ui.components.LessonPickerSheet
import vn.kotojp.app.ui.theme.LocalKotoColors
import vn.kotojp.app.ui.theme.kotoCardBorder

private val STATUS_FILTERS = listOf("Tất cả" to 0, "Yêu thích" to 1, "Cần ôn" to 2, "Đã thuộc" to 3)

@OptIn(ExperimentalMaterial3Api::class, ExperimentalLayoutApi::class)
@Composable
fun DictionaryScreen(
    state: UiState,
    vm: KotoJpViewModel,
    modifier: Modifier = Modifier,
    initialQuery: String = "",
    initialLesson: Int = -1,
    navNonce: Int = 0
) {
    var query by rememberSaveable { mutableStateOf(initialQuery) }
    var lessonFilter by rememberSaveable { mutableIntStateOf(initialLesson) }
    var statusFilter by rememberSaveable { mutableIntStateOf(0) }
    var selectedVocabSnapshot by remember { mutableStateOf<VocabEntry?>(null) }
    var showLessonPicker by remember { mutableStateOf(false) }
    val focusManager = LocalFocusManager.current
    val listState = rememberLazyListState()
    val kotoColors = LocalKotoColors.current

    LaunchedEffect(navNonce) {
        if (navNonce > 0) {
            query = initialQuery
            lessonFilter = initialLesson
            statusFilter = 0
            vm.searchVocab(initialQuery, initialLesson, 0, immediate = true)
        }
    }

    // Dismiss IME when scrolling the results list
    LaunchedEffect(listState.isScrollInProgress) {
        if (listState.isScrollInProgress) focusManager.clearFocus()
    }

    val hasActiveFilter = query.isNotBlank() || lessonFilter != -1 || statusFilter != 0

    Column(
        modifier = modifier
            .fillMaxSize()
            .padding(horizontal = 16.dp, vertical = 6.dp),
        verticalArrangement = Arrangement.spacedBy(8.dp)
    ) {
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
            keyboardOptions = KeyboardOptions(imeAction = ImeAction.Search),
            keyboardActions = KeyboardActions(onSearch = { focusManager.clearFocus() }),
            trailingIcon = {
                if (query.isNotEmpty()) {
                    IconButton(onClick = {
                        query = ""
                        vm.searchVocab("", lessonFilter, statusFilter, immediate = true)
                    }) {
                        Icon(
                            painterResource(R.drawable.ic_ui_close),
                            contentDescription = "Xóa từ khóa",
                            modifier = Modifier.size(18.dp)
                        )
                    }
                }
            }
        )

        // Row 1: Lesson Picker + Status Chips (kept separate from display setting)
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
                        if (lessonFilter == -1) "Tất cả bài học" else "Bài $lessonFilter",
                        maxLines = 1,
                        softWrap = false
                    )
                },
                trailingIcon = {
                    Icon(
                        painterResource(R.drawable.ic_ui_chevron_down),
                        contentDescription = null,
                        modifier = Modifier.size(16.dp)
                    )
                }
            )
            STATUS_FILTERS.forEach { (lbl, sf) ->
                FilterChip(
                    selected = statusFilter == sf,
                    onClick = {
                        statusFilter = sf
                        vm.searchVocab(query, lessonFilter, sf, immediate = true)
                    },
                    label = { Text(lbl, maxLines = 1, softWrap = false) }
                )
            }
        }

        // Result count bar + inline Reset button
        Row(
            modifier = Modifier.fillMaxWidth(),
            horizontalArrangement = Arrangement.SpaceBetween,
            verticalAlignment = Alignment.CenterVertically
        ) {
            Text(
                text = if (hasActiveFilter) "${state.vocabResults.size} kết quả"
                else "${state.vocabResults.size} từ vựng",
                fontSize = 12.sp,
                fontWeight = FontWeight.SemiBold,
                color = MaterialTheme.colorScheme.onSurfaceVariant
            )
            if (hasActiveFilter) {
                TextButton(
                    onClick = {
                        query = ""
                        lessonFilter = -1
                        statusFilter = 0
                        vm.searchVocab("", -1, 0, immediate = true)
                    }
                ) {
                    Text("Đặt lại bộ lọc", fontSize = 12.sp)
                }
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
                    if (hasActiveFilter) {
                        OutlinedButton(
                            onClick = {
                                query = ""
                                lessonFilter = -1
                                statusFilter = 0
                                vm.searchVocab("", -1, 0, immediate = true)
                            },
                            modifier = Modifier.heightIn(min = 48.dp)
                        ) {
                            Text("Đặt lại bộ lọc")
                        }
                    }
                }
            }
        } else {
            LazyColumn(
                state = listState,
                modifier = Modifier.weight(1f),
                verticalArrangement = Arrangement.spacedBy(8.dp),
                contentPadding = PaddingValues(bottom = 12.dp)
            ) {
                items(
                    items = state.vocabResults,
                    key = { it.id },
                    contentType = { "vocab_row" }
                ) { v ->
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
                                        Icon(
                                            painterResource(R.drawable.ic_ui_star_filled),
                                            contentDescription = "Yêu thích",
                                            tint = kotoColors.hardColor,
                                            modifier = Modifier.size(15.dp)
                                        )
                                    }
                                    if (v.isMastered) {
                                        Icon(
                                            painterResource(R.drawable.ic_ui_check),
                                            contentDescription = "Đã thuộc",
                                            tint = kotoColors.goodColor,
                                            modifier = Modifier.size(15.dp)
                                        )
                                    }
                                    Surface(
                                        shape = RoundedCornerShape(999.dp),
                                        color = MaterialTheme.colorScheme.surfaceVariant
                                    ) {
                                        Text(
                                            "Bài ${v.lesson}",
                                            fontSize = 10.5.sp,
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
                                    color = kotoColors.accentText,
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
    }

    if (showLessonPicker) {
        LessonPickerSheet(
            lessons = state.lessons,
            selectedLesson = lessonFilter,
            onSelect = { lesson ->
                lessonFilter = lesson
                vm.searchVocab(query, lesson, statusFilter, immediate = true)
            },
            onDismiss = { showLessonPicker = false }
        )
    }

    selectedVocabSnapshot?.let { snap ->
        val v = state.vocabResults.find { it.id == snap.id } ?: snap
        var rubies by remember(v.id) { mutableStateOf<List<RubySegment>>(listOf(RubySegment(v.kanji, v.hiragana.takeIf { it.isNotBlank() && it != v.kanji }))) }
        LaunchedEffect(v.id) { rubies = vm.getFurigana(v) }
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
                    DetailTag("Bài ${v.lesson}", MaterialTheme.colorScheme.primaryContainer, MaterialTheme.colorScheme.onPrimaryContainer)
                    val (lBg, lFg) = when (v.level.uppercase()) {
                        "N5" -> kotoColors.n5Bg to kotoColors.n5Fg
                        "N4" -> kotoColors.n4Bg to kotoColors.n4Fg
                        else -> MaterialTheme.colorScheme.primaryContainer to MaterialTheme.colorScheme.onPrimaryContainer
                    }
                    DetailTag(v.level, lBg, lFg)
                    if (v.wordType.isNotBlank()) {
                        DetailTag(v.wordType, MaterialTheme.colorScheme.secondaryContainer, MaterialTheme.colorScheme.onSecondaryContainer)
                    }
                }

                FuriganaText(rubies, fontSizeSp = 30f)

                val subParts = buildList {
                    if (state.showRomaji && v.romaji.isNotBlank()) add(v.romaji)
                    if (v.hanviet.isNotBlank()) add(v.hanviet)
                }
                if (subParts.isNotEmpty()) {
                    Text(
                        subParts.joinToString("  ·  "),
                        fontSize = 13.5.sp,
                        fontWeight = FontWeight.Medium,
                        color = MaterialTheme.colorScheme.onSurfaceVariant
                    )
                }
                Text(v.meaning, fontSize = 19.sp, fontWeight = FontWeight.Bold)

                Row(modifier = Modifier.fillMaxWidth(), horizontalArrangement = Arrangement.spacedBy(8.dp)) {
                    OutlinedButton(
                        onClick = { vm.speak(v.hiragana.ifBlank { v.kanji }, slow = false) },
                        modifier = Modifier.weight(1f).heightIn(min = 48.dp),
                        contentPadding = PaddingValues(horizontal = 8.dp)
                    ) {
                        Icon(painterResource(R.drawable.ic_ui_speaker), contentDescription = null, modifier = Modifier.size(16.dp))
                        Spacer(Modifier.width(5.dp))
                        Text("Nghe", fontSize = 12.5.sp, maxLines = 1, softWrap = false)
                    }
                    OutlinedButton(
                        onClick = { vm.speak(v.hiragana.ifBlank { v.kanji }, slow = true) },
                        modifier = Modifier.weight(1f).heightIn(min = 48.dp),
                        contentPadding = PaddingValues(horizontal = 8.dp)
                    ) {
                        Icon(painterResource(R.drawable.ic_ui_speaker_slow), contentDescription = null, modifier = Modifier.size(16.dp))
                        Spacer(Modifier.width(5.dp))
                        Text("Nghe chậm", fontSize = 12.5.sp, maxLines = 1, softWrap = false)
                    }
                }
                Row(modifier = Modifier.fillMaxWidth(), horizontalArrangement = Arrangement.spacedBy(8.dp)) {
                    OutlinedButton(
                        onClick = { vm.toggleFavorite(v.id) },
                        modifier = Modifier.weight(1f).heightIn(min = 48.dp),
                        contentPadding = PaddingValues(horizontal = 8.dp)
                    ) {
                        Icon(
                            painterResource(if (v.isFavorite) R.drawable.ic_ui_star_filled else R.drawable.ic_ui_star),
                            contentDescription = null,
                            modifier = Modifier.size(16.dp)
                        )
                        Spacer(Modifier.width(5.dp))
                        Text(
                            if (v.isFavorite) "Đã thích" else "Yêu thích",
                            fontSize = 12.5.sp,
                            maxLines = 1,
                            softWrap = false
                        )
                    }
                    if (v.isMastered) {
                        Button(
                            onClick = { vm.toggleMastered(v.id) },
                            modifier = Modifier.weight(1f).heightIn(min = 48.dp),
                            contentPadding = PaddingValues(horizontal = 8.dp)
                        ) {
                            Icon(painterResource(R.drawable.ic_ui_check), contentDescription = null, modifier = Modifier.size(16.dp))
                            Spacer(Modifier.width(5.dp))
                            Text("Đã thuộc", fontSize = 12.5.sp, maxLines = 1, softWrap = false)
                        }
                    } else {
                        OutlinedButton(
                            onClick = { vm.toggleMastered(v.id) },
                            modifier = Modifier.weight(1f).heightIn(min = 48.dp),
                            contentPadding = PaddingValues(horizontal = 8.dp)
                        ) {
                            Icon(painterResource(R.drawable.ic_ui_check), contentDescription = null, modifier = Modifier.size(16.dp))
                            Spacer(Modifier.width(5.dp))
                            Text("Thuộc", fontSize = 12.5.sp, maxLines = 1, softWrap = false)
                        }
                    }
                }

                if (v.exampleJp.isNotBlank()) {
                    Card(colors = CardDefaults.cardColors(containerColor = MaterialTheme.colorScheme.surfaceVariant)) {
                        Column(
                            modifier = Modifier.padding(12.dp),
                            verticalArrangement = Arrangement.spacedBy(5.dp)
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
                                    color = kotoColors.accentText
                                )
                                OutlinedButton(
                                    onClick = { vm.speak(v.exampleJp, slow = false) },
                                    modifier = Modifier.heightIn(min = 40.dp),
                                    contentPadding = PaddingValues(horizontal = 10.dp)
                                ) {
                                    Icon(painterResource(R.drawable.ic_ui_speaker), contentDescription = null, modifier = Modifier.size(14.dp))
                                    Spacer(Modifier.width(4.dp))
                                    Text("Đọc câu", fontSize = 12.sp, maxLines = 1, softWrap = false)
                                }
                            }
                            Text(v.exampleJp, fontWeight = FontWeight.SemiBold, fontSize = 15.sp)
                            if (state.showRomaji && v.exampleRomaji.isNotBlank()) {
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
                Spacer(Modifier.height(16.dp))
            }
        }
    }
}

@Composable
private fun DetailTag(text: String, bg: Color, fg: Color) {
    Surface(
        shape = RoundedCornerShape(999.dp),
        color = bg
    ) {
        Text(
            text = text,
            fontSize = 11.sp,
            fontWeight = FontWeight.SemiBold,
            color = fg,
            modifier = Modifier.padding(horizontal = 10.dp, vertical = 3.dp)
        )
    }
}
