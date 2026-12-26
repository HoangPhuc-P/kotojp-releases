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
import uniffi.kotojp_core.DictEntry
import uniffi.kotojp_core.KanjiInfo
import uniffi.kotojp_core.RubySegment
import vn.kotojp.app.KotoJpViewModel
import vn.kotojp.app.R
import vn.kotojp.app.UiState
import vn.kotojp.app.ui.components.FuriganaText
import vn.kotojp.app.ui.theme.LocalKotoColors
import vn.kotojp.app.ui.theme.kotoCardBorder

private val SOURCE_FILTERS = listOf(
    "Tất cả" to 0,
    "Giáo trình N3" to 1,
    "N5–N1" to 2,
    "Từ của tôi" to 3
)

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
    var sourceFilter by rememberSaveable { mutableIntStateOf(if (initialLesson > 0) 1 else 0) }
    var resultLimit by rememberSaveable { mutableIntStateOf(100) }
    var selectedEntry by remember { mutableStateOf<DictEntry?>(null) }
    val focusManager = LocalFocusManager.current
    val listState = rememberLazyListState()
    val kotoColors = LocalKotoColors.current

    LaunchedEffect(navNonce) {
        if (navNonce > 0) {
            query = initialQuery
            sourceFilter = if (initialLesson > 0) 1 else 0
            resultLimit = 100
            vm.quickLookupDict(query, sourceFilter, resultLimit)
        }
    }

    LaunchedEffect(listState.isScrollInProgress) {
        if (listState.isScrollInProgress) focusManager.clearFocus()
    }

    val hasActiveFilter = query.isNotBlank() || sourceFilter != 0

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
                resultLimit = 100
                vm.quickLookupDict(it, sourceFilter, 100)
            },
            modifier = Modifier.fillMaxWidth(),
            placeholder = {
                Text(
                    "Tìm Kanji, Kana, Romaji, Anh, Việt, Gairaigo...",
                    fontSize = 13.sp,
                    maxLines = 1,
                    overflow = TextOverflow.Ellipsis
                )
            },
            singleLine = true,
            shape = RoundedCornerShape(14.dp),
            keyboardOptions = KeyboardOptions(imeAction = ImeAction.Search),
            keyboardActions = KeyboardActions(onSearch = {
                if (query.isNotBlank()) vm.recordSearchQuery(query)
                focusManager.clearFocus()
            }),
            trailingIcon = {
                if (query.isNotEmpty()) {
                    IconButton(onClick = {
                        query = ""
                        resultLimit = 100
                        vm.quickLookupDict("", sourceFilter, 100)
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
            SOURCE_FILTERS.forEach { (lbl, sf) ->
                FilterChip(
                    selected = sourceFilter == sf,
                    onClick = {
                        sourceFilter = sf
                        resultLimit = 100
                        vm.quickLookupDict(query, sf, 100)
                    },
                    label = { Text(lbl, maxLines = 1, softWrap = false) }
                )
            }
        }

        if (query.isBlank() && state.searchHistory.isNotEmpty()) {
            FlowRow(
                horizontalArrangement = Arrangement.spacedBy(6.dp),
                verticalArrangement = Arrangement.spacedBy(4.dp)
            ) {
                state.searchHistory.take(5).forEach { hq ->
                    FilterChip(
                        selected = false,
                        onClick = {
                            query = hq
                            vm.quickLookupDict(hq, sourceFilter, 100)
                        },
                        leadingIcon = {
                            Icon(painterResource(R.drawable.ic_ui_history), contentDescription = null, modifier = Modifier.size(14.dp))
                        },
                        label = { Text(hq, fontSize = 11.5.sp, maxLines = 1) }
                    )
                }
                TextButton(onClick = { vm.clearSearchHistory() }) {
                    Text("Xóa lịch sử", fontSize = 11.5.sp)
                }
            }
        }

        state.dictDeinflections.firstOrNull()?.let { d ->
            Surface(
                color = MaterialTheme.colorScheme.primaryContainer,
                shape = RoundedCornerShape(10.dp),
                modifier = Modifier.fillMaxWidth()
            ) {
                Text(
                    "Tách thể: '${d.surface}' → ${d.baseForm} (${d.reason})",
                    fontSize = 12.sp,
                    fontWeight = FontWeight.SemiBold,
                    color = MaterialTheme.colorScheme.onPrimaryContainer,
                    modifier = Modifier.padding(horizontal = 10.dp, vertical = 6.dp)
                )
            }
        }

        Row(
            modifier = Modifier.fillMaxWidth(),
            horizontalArrangement = Arrangement.SpaceBetween,
            verticalAlignment = Alignment.CenterVertically
        ) {
            Text(
                text = if (hasActiveFilter) "${state.dictEntries.size} kết quả"
                else "${state.dictEntries.size} mục đang hiển thị (23.000+ từ)",
                fontSize = 12.sp,
                fontWeight = FontWeight.SemiBold,
                color = MaterialTheme.colorScheme.onSurfaceVariant
            )
            if (hasActiveFilter) {
                TextButton(onClick = {
                    query = ""
                    sourceFilter = 0
                    resultLimit = 100
                    vm.quickLookupDict("", 0, 100)
                }) {
                    Text("Đặt lại bộ lọc", fontSize = 12.sp)
                }
            }
        }

        if (state.dictEntries.isEmpty()) {
            Box(
                modifier = Modifier.fillMaxWidth().weight(1f),
                contentAlignment = Alignment.Center
            ) {
                Text("Không tìm thấy từ vựng phù hợp", color = MaterialTheme.colorScheme.onSurfaceVariant, fontSize = 14.sp)
            }
        } else {
            LazyColumn(
                state = listState,
                modifier = Modifier.weight(1f),
                verticalArrangement = Arrangement.spacedBy(8.dp),
                contentPadding = PaddingValues(bottom = 12.dp)
            ) {
                items(items = state.dictEntries, key = { it.id }, contentType = { "dict_row" }) { e ->
                    Card(
                        modifier = Modifier
                            .fillMaxWidth()
                            .clickable {
                                if (query.isNotBlank()) vm.recordSearchQuery(query)
                                selectedEntry = e
                            },
                        colors = CardDefaults.cardColors(containerColor = MaterialTheme.colorScheme.surface),
                        border = kotoCardBorder(),
                        shape = RoundedCornerShape(14.dp)
                    ) {
                        Column(modifier = Modifier.padding(14.dp), verticalArrangement = Arrangement.spacedBy(4.dp)) {
                            Row(
                                modifier = Modifier.fillMaxWidth(),
                                horizontalArrangement = Arrangement.SpaceBetween,
                                verticalAlignment = Alignment.CenterVertically
                            ) {
                                Text(
                                    text = e.kanji,
                                    fontSize = 18.sp,
                                    fontWeight = FontWeight.Bold,
                                    maxLines = 2,
                                    overflow = TextOverflow.Ellipsis,
                                    modifier = Modifier.weight(1f).padding(end = 8.dp)
                                )
                                Row(horizontalArrangement = Arrangement.spacedBy(6.dp), verticalAlignment = Alignment.CenterVertically) {
                                    if (e.isInSrs) {
                                        Icon(
                                            painterResource(R.drawable.ic_ui_check),
                                            contentDescription = "Trong SRS",
                                            tint = kotoColors.goodColor,
                                            modifier = Modifier.size(15.dp)
                                        )
                                    }
                                    Surface(shape = RoundedCornerShape(999.dp), color = MaterialTheme.colorScheme.surfaceVariant) {
                                        Text(
                                            text = if (e.vocabId != null) "N3" else if (e.level == "EXP") "Mở rộng" else e.level,
                                            fontSize = 10.5.sp,
                                            color = MaterialTheme.colorScheme.onSurfaceVariant,
                                            modifier = Modifier.padding(horizontal = 7.dp, vertical = 2.dp)
                                        )
                                    }
                                }
                            }
                            if (e.hiragana.isNotBlank() && e.hiragana != e.kanji) {
                                Text(e.hiragana, fontSize = 13.sp, color = kotoColors.accentText, maxLines = 1, overflow = TextOverflow.Ellipsis)
                            }
                            Text(
                                text = e.meaningVi.ifBlank { e.meaningEn },
                                fontSize = 13.sp,
                                color = MaterialTheme.colorScheme.onSurfaceVariant,
                                maxLines = 2,
                                overflow = TextOverflow.Ellipsis
                            )
                        }
                    }
                }
                if (state.dictEntries.size >= resultLimit && resultLimit < 500) {
                    item {
                        OutlinedButton(
                            onClick = {
                                resultLimit = (resultLimit + 100).coerceAtMost(500)
                                vm.quickLookupDict(query, sourceFilter, resultLimit)
                            },
                            modifier = Modifier.fillMaxWidth().heightIn(min = 46.dp)
                        ) {
                            Text("Tải thêm kết quả")
                        }
                    }
                }
            }
        }
    }

    selectedEntry?.let { snap ->
        val e = state.dictEntries.find { it.id == snap.id } ?: snap
        val noteId = e.vocabId ?: e.id
        var rubies by remember(e.id) { mutableStateOf<List<RubySegment>>(listOf(RubySegment(e.kanji, e.hiragana.takeIf { it.isNotBlank() && it != e.kanji }))) }
        var kanjiInfos by remember(e.id) { mutableStateOf<List<KanjiInfo>>(emptyList()) }
        var activeKanji by remember(e.id) { mutableStateOf<KanjiInfo?>(null) }
        var compounds by remember(e.id) { mutableStateOf<List<DictEntry>>(emptyList()) }
        var showConj by remember(e.id) { mutableStateOf(false) }
        var userNote by remember(noteId) { mutableStateOf("") }
        var noteSaved by remember(noteId) { mutableStateOf(false) }
        val conjugations = remember(e.id) { vm.getConjugations(e.kanji, e.hiragana, e.posTags) }

        LaunchedEffect(e.id) {
            rubies = vm.getFurigana(
                uniffi.kotojp_core.VocabEntry(
                    id = e.id, lesson = 0, lessonTitle = "", kanji = e.kanji, hiragana = e.hiragana,
                    romaji = e.romaji, hanviet = e.hanviet, meaning = e.meaningVi, wordType = e.wordType,
                    level = e.level, exampleJp = e.exampleJp, exampleRomaji = "", exampleVi = e.exampleVi,
                    note = "", isFavorite = false, isMastered = false,
                    srsState = uniffi.kotojp_core.CardState.NEW, dueAt = 0, reps = 0, lapses = 0,
                    stability = 0.0, difficulty = 0.0
                )
            )
            kanjiInfos = vm.lookupKanji(e.kanji)
            userNote = vm.getUserNote(noteId)
        }
        LaunchedEffect(activeKanji?.character) {
            val ch = activeKanji?.character ?: return@LaunchedEffect
            compounds = vm.findKanjiCompounds(ch)
        }

        val sheetState = rememberModalBottomSheetState(skipPartiallyExpanded = true)
        ModalBottomSheet(onDismissRequest = { selectedEntry = null }, sheetState = sheetState) {
            Column(
                modifier = Modifier
                    .fillMaxWidth()
                    .navigationBarsPadding()
                    .verticalScroll(rememberScrollState())
                    .padding(horizontal = 20.dp, vertical = 6.dp),
                verticalArrangement = Arrangement.spacedBy(10.dp)
            ) {
                FlowRow(horizontalArrangement = Arrangement.spacedBy(6.dp), verticalArrangement = Arrangement.spacedBy(6.dp)) {
                    DetailTag(if (e.level == "EXP") "Mở rộng" else e.level, MaterialTheme.colorScheme.primaryContainer, MaterialTheme.colorScheme.onPrimaryContainer)
                    if (e.wordType.isNotBlank()) DetailTag(e.wordType, MaterialTheme.colorScheme.secondaryContainer, MaterialTheme.colorScheme.onSecondaryContainer)
                    if (e.gairaigoOrigin.isNotBlank()) DetailTag("Gốc: ${e.gairaigoOrigin}", kotoColors.n4Bg, kotoColors.n4Fg)
                }

                FuriganaText(rubies, fontSizeSp = 30f)

                if (e.pitchAccent >= 0) {
                    PitchAccentRow(e.hiragana, e.pitchAccent)
                }

                val subParts = buildList {
                    if (state.showRomaji && e.romaji.isNotBlank()) add(e.romaji)
                    if (e.hanviet.isNotBlank()) add(e.hanviet)
                }
                if (subParts.isNotEmpty()) {
                    Text(subParts.joinToString("  ·  "), fontSize = 13.5.sp, fontWeight = FontWeight.Medium, color = MaterialTheme.colorScheme.onSurfaceVariant)
                }

                if (e.meaningVi.isNotBlank()) {
                    Text(e.meaningVi, fontSize = 19.sp, fontWeight = FontWeight.Bold)
                }
                if (e.meaningEn.isNotBlank()) {
                    Text("EN: ${e.meaningEn}", fontSize = if (e.meaningVi.isBlank()) 17.sp else 13.5.sp, fontWeight = if (e.meaningVi.isBlank()) FontWeight.Bold else FontWeight.Normal, color = MaterialTheme.colorScheme.onSurfaceVariant)
                }

                Row(modifier = Modifier.fillMaxWidth(), horizontalArrangement = Arrangement.spacedBy(8.dp)) {
                    OutlinedButton(onClick = { vm.speak(e.hiragana.ifBlank { e.kanji }, slow = false) }, modifier = Modifier.weight(1f).heightIn(min = 46.dp)) {
                        Icon(painterResource(R.drawable.ic_ui_speaker), contentDescription = null, modifier = Modifier.size(16.dp))
                        Spacer(Modifier.width(4.dp))
                        Text("Nghe", fontSize = 12.5.sp)
                    }
                    OutlinedButton(onClick = { vm.speak(e.hiragana.ifBlank { e.kanji }, slow = true) }, modifier = Modifier.weight(1f).heightIn(min = 46.dp)) {
                        Icon(painterResource(R.drawable.ic_ui_speaker_slow), contentDescription = null, modifier = Modifier.size(16.dp))
                        Spacer(Modifier.width(4.dp))
                        Text("Chậm", fontSize = 12.5.sp)
                    }
                    if (!e.isInSrs) {
                        Button(onClick = { vm.mineDictEntryToSrs(e.id) }, modifier = Modifier.weight(1.3f).heightIn(min = 46.dp)) {
                            Icon(painterResource(R.drawable.ic_ui_plus), contentDescription = null, modifier = Modifier.size(16.dp))
                            Spacer(Modifier.width(4.dp))
                            Text("Thêm SRS", fontSize = 12.5.sp, maxLines = 1)
                        }
                    } else {
                        val sv = state.vocabResults.find { it.id == (e.vocabId ?: e.id) }
                        if (sv != null) {
                            OutlinedButton(onClick = { vm.toggleFavorite(sv.id) }, modifier = Modifier.weight(1f).heightIn(min = 46.dp)) {
                                Icon(painterResource(if (sv.isFavorite) R.drawable.ic_ui_star_filled else R.drawable.ic_ui_star), contentDescription = null, modifier = Modifier.size(16.dp))
                                Text(if (sv.isFavorite) " Thích" else " Lưu", fontSize = 12.sp, maxLines = 1)
                            }
                        }
                    }
                }

                if (e.exampleJp.isNotBlank()) {
                    Card(colors = CardDefaults.cardColors(containerColor = MaterialTheme.colorScheme.surfaceVariant)) {
                        Column(modifier = Modifier.padding(12.dp), verticalArrangement = Arrangement.spacedBy(5.dp)) {
                            Text("VÍ DỤ MINH HỌA", fontSize = 11.sp, fontWeight = FontWeight.Bold, color = kotoColors.accentText)
                            Text(e.exampleJp, fontWeight = FontWeight.SemiBold, fontSize = 15.sp)
                            if (e.exampleVi.isNotBlank()) Text(e.exampleVi, fontSize = 13.sp)
                        }
                    }
                }

                if (kanjiInfos.isNotEmpty()) {
                    Text("Phân tích chữ Hán", fontWeight = FontWeight.Bold, fontSize = 13.5.sp)
                    FlowRow(horizontalArrangement = Arrangement.spacedBy(8.dp), verticalArrangement = Arrangement.spacedBy(6.dp)) {
                        kanjiInfos.forEach { k ->
                            val active = activeKanji?.character == k.character
                            Surface(
                                shape = RoundedCornerShape(12.dp),
                                color = if (active) MaterialTheme.colorScheme.primaryContainer else MaterialTheme.colorScheme.surfaceVariant,
                                modifier = Modifier.clickable { activeKanji = k }
                            ) {
                                Column(modifier = Modifier.padding(horizontal = 12.dp, vertical = 8.dp), horizontalAlignment = Alignment.CenterHorizontally) {
                                    Text(k.character, fontSize = 22.sp, fontWeight = FontWeight.Bold)
                                    Text(k.hanviet.split(',').firstOrNull()?.trim().orEmpty().ifBlank { "${k.strokeCount} nét" }, fontSize = 10.5.sp, fontWeight = FontWeight.SemiBold)
                                }
                            }
                        }
                    }
                    activeKanji?.let { kd ->
                        Card(colors = CardDefaults.cardColors(containerColor = MaterialTheme.colorScheme.surfaceVariant)) {
                            Column(modifier = Modifier.padding(12.dp), verticalArrangement = Arrangement.spacedBy(4.dp)) {
                                Text("${kd.character} — ${kd.hanviet.ifBlank { kd.meaningEn }} · ${kd.strokeCount} nét · Bộ: ${kd.radical.ifBlank { "—" }}", fontWeight = FontWeight.Bold, fontSize = 13.sp)
                                Text("On: ${kd.onReadings.ifBlank { "—" }}  |  Kun: ${kd.kunReadings.ifBlank { "—" }}", fontSize = 12.sp)
                                if (kd.meaningEn.isNotBlank()) Text("Nghĩa: ${kd.meaningEn}", fontSize = 12.sp, color = MaterialTheme.colorScheme.onSurfaceVariant)
                                if (compounds.isNotEmpty()) {
                                    FlowRow(horizontalArrangement = Arrangement.spacedBy(6.dp), verticalArrangement = Arrangement.spacedBy(4.dp)) {
                                        compounds.take(5).forEach { comp ->
                                            FilterChip(selected = false, onClick = { selectedEntry = comp }, label = { Text("${comp.kanji} (${comp.hiragana})", fontSize = 11.sp) })
                                        }
                                    }
                                }
                            }
                        }
                    }
                }

                if (conjugations.isNotEmpty()) {
                    OutlinedButton(onClick = { showConj = !showConj }, modifier = Modifier.fillMaxWidth()) {
                        Icon(painterResource(if (showConj) R.drawable.ic_ui_chevron_down else R.drawable.ic_ui_chevron_right), contentDescription = null, modifier = Modifier.size(16.dp))
                        Spacer(Modifier.width(6.dp))
                        Text("Bảng chia thể (${conjugations.size} dạng)")
                    }
                    if (showConj) {
                        Card(colors = CardDefaults.cardColors(containerColor = MaterialTheme.colorScheme.surfaceVariant)) {
                            Column(modifier = Modifier.padding(12.dp), verticalArrangement = Arrangement.spacedBy(6.dp)) {
                                conjugations.forEach { r ->
                                    Row(modifier = Modifier.fillMaxWidth(), horizontalArrangement = Arrangement.SpaceBetween, verticalAlignment = Alignment.CenterVertically) {
                                        Text(r.formName, fontSize = 12.sp, color = MaterialTheme.colorScheme.onSurfaceVariant, modifier = Modifier.width(92.dp))
                                        Text("${r.japanese} (${r.romaji})", fontSize = 13.sp, fontWeight = FontWeight.SemiBold, modifier = Modifier.weight(1f))
                                        IconButton(onClick = { vm.speak(r.reading) }, modifier = Modifier.size(30.dp)) {
                                            Icon(painterResource(R.drawable.ic_ui_speaker), contentDescription = "Nghe", modifier = Modifier.size(15.dp))
                                        }
                                    }
                                }
                            }
                        }
                    }
                }

                // Personal Note editor
                Text("Ghi chú cá nhân (đồng bộ qua QR)", fontWeight = FontWeight.Bold, fontSize = 13.sp)
                Row(modifier = Modifier.fillMaxWidth(), horizontalArrangement = Arrangement.spacedBy(8.dp), verticalAlignment = Alignment.CenterVertically) {
                    OutlinedTextField(
                        value = userNote,
                        onValueChange = { userNote = it; noteSaved = false },
                        placeholder = { Text("Thêm mẹo nhớ riêng của bạn...", fontSize = 12.5.sp) },
                        modifier = Modifier.weight(1f),
                        singleLine = true
                    )
                    Button(onClick = { vm.setUserNote(noteId, userNote); noteSaved = true }) {
                        Text(if (noteSaved) "Đã lưu" else "Lưu")
                    }
                }

                Spacer(Modifier.height(16.dp))
            }
        }
    }
}

@OptIn(ExperimentalLayoutApi::class)
@Composable
private fun PitchAccentRow(reading: String, downstep: Int) {
    val morae = remember(reading) {
        val out = mutableListOf<String>()
        for (ch in reading) {
            if (ch in "ゃゅょぁぃぅぇぉャュョァィゥェォ" && out.isNotEmpty()) {
                out[out.lastIndex] = out.last() + ch
            } else {
                out.add(ch.toString())
            }
        }
        out
    }
    if (morae.isEmpty()) return
    val label = when {
        downstep == 0 -> "Bằng (Heiban) [0]"
        downstep == 1 -> "Đầu cao (Atamadaka) [1]"
        downstep >= morae.size -> "Cuối cao (Odaka) [$downstep]"
        else -> "Giữa cao (Nakadaka) [$downstep]"
    }
    FlowRow(horizontalArrangement = Arrangement.spacedBy(8.dp), verticalArrangement = Arrangement.Center) {
        Row(verticalAlignment = Alignment.Bottom) {
            morae.forEachIndexed { i, m ->
                val idx = i + 1
                val isHigh = when (downstep) {
                    0 -> idx >= 2
                    1 -> idx == 1
                    else -> idx in 2..downstep
                }
                val hasDrop = downstep > 0 && idx == downstep
                Column(horizontalAlignment = Alignment.CenterHorizontally) {
                    Row(verticalAlignment = Alignment.Bottom, modifier = Modifier.height(8.dp)) {
                        Box(
                            modifier = Modifier
                                .width(18.dp)
                                .height(if (isHigh) 2.5.dp else 1.5.dp)
                                .padding(bottom = if (isHigh) 0.dp else 0.dp)
                                .background(if (isHigh) MaterialTheme.colorScheme.secondary else MaterialTheme.colorScheme.outlineVariant)
                        )
                        if (hasDrop) {
                            Box(modifier = Modifier.width(2.dp).height(8.dp).background(MaterialTheme.colorScheme.secondary))
                        }
                    }
                    Text(
                        m,
                        fontSize = 13.sp,
                        fontWeight = FontWeight.SemiBold,
                        color = if (isHigh) MaterialTheme.colorScheme.secondary else MaterialTheme.colorScheme.onSurface
                    )
                }
            }
        }
        DetailTag(label, MaterialTheme.colorScheme.secondaryContainer, MaterialTheme.colorScheme.onSecondaryContainer)
    }
}

@Composable
private fun DetailTag(text: String, bg: Color, fg: Color) {
    Surface(shape = RoundedCornerShape(999.dp), color = bg) {
        Text(
            text = text,
            fontSize = 11.sp,
            fontWeight = FontWeight.SemiBold,
            color = fg,
            modifier = Modifier.padding(horizontal = 10.dp, vertical = 3.dp)
        )
    }
}
