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
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.shape.RoundedCornerShape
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
import androidx.compose.material3.rememberModalBottomSheetState
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableIntStateOf
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.res.painterResource
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.text.style.TextOverflow
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp
import uniffi.kotojp_core.ConjugationItem
import uniffi.kotojp_core.PitchMora
import uniffi.kotojp_core.RubySegment
import uniffi.kotojp_core.VocabEntry
import vn.kotojp.app.KotoJpViewModel
import vn.kotojp.app.R
import vn.kotojp.app.UiState
import vn.kotojp.app.ui.components.FuriganaText
import vn.kotojp.app.ui.components.LessonPickerSheet
import vn.kotojp.app.ui.theme.kotoCardBorder

@OptIn(ExperimentalMaterial3Api::class, ExperimentalLayoutApi::class)
@Composable
fun DictionaryScreen(
    state: UiState,
    vm: KotoJpViewModel,
    initialQuery: String = "",
    initialLesson: Int = -1,
    navNonce: Int = 0
) {
    var query by remember { mutableStateOf(initialQuery) }
    var lessonFilter by remember { mutableIntStateOf(initialLesson) }
    var statusFilter by remember { mutableIntStateOf(0) }
    var selectedVocabSnapshot by remember { mutableStateOf<VocabEntry?>(null) }
    var showLessonPicker by remember { mutableStateOf(false) }

    LaunchedEffect(navNonce) {
        if (navNonce > 0) {
            query = initialQuery
            lessonFilter = initialLesson
            vm.searchVocab(initialQuery, initialLesson, statusFilter)
        }
    }

    Column(
        modifier = Modifier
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
            trailingIcon = {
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

                details?.let { (rubies, _, _) ->
                    FuriganaText(rubies, fontSizeSp = 30f)
                }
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
                Spacer(Modifier.height(16.dp))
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
