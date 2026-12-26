package vn.kotojp.app

import android.content.Intent
import android.os.Bundle
import android.speech.tts.TextToSpeech
import androidx.activity.ComponentActivity
import androidx.activity.compose.setContent
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.navigationBarsPadding
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.foundation.verticalScroll
import androidx.compose.material3.Button
import androidx.compose.material3.Card
import androidx.compose.material3.CardDefaults
import androidx.compose.material3.ExperimentalMaterial3Api
import androidx.compose.material3.Icon
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.ModalBottomSheet
import androidx.compose.material3.OutlinedButton
import androidx.compose.material3.OutlinedTextField
import androidx.compose.material3.Surface
import androidx.compose.material3.Text
import androidx.compose.material3.rememberModalBottomSheetState
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.rememberCoroutineScope
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.res.painterResource
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.launch
import kotlinx.coroutines.withContext
import uniffi.kotojp_core.DictEntry
import uniffi.kotojp_core.KotoJpCore
import uniffi.kotojp_core.QuickLookupResult
import uniffi.kotojp_core.dictPackVersion
import uniffi.kotojp_core.vocabDatasetVersion
import vn.kotojp.app.ui.theme.KotoTheme
import java.io.File
import java.util.Locale

class QuickLookupActivity : ComponentActivity(), TextToSpeech.OnInitListener {
    private var core: KotoJpCore? = null
    private var tts: TextToSpeech? = null
    private var ttsReady = false

    @OptIn(ExperimentalMaterial3Api::class)
    override fun onCreate(savedInstanceState: Bundle?) {
        super.onCreate(savedInstanceState)
        val initialText = when (intent?.action) {
            Intent.ACTION_PROCESS_TEXT -> intent.getCharSequenceExtra(Intent.EXTRA_PROCESS_TEXT)?.toString()
            Intent.ACTION_SEND -> intent.getStringExtra(Intent.EXTRA_TEXT)
            else -> ""
        }?.trim().orEmpty().take(64)

        tts = TextToSpeech(this, this)

        setContent {
            var query by remember { mutableStateOf(initialText) }
            var result by remember { mutableStateOf<QuickLookupResult?>(null) }
            var toast by remember { mutableStateOf("") }
            var dark by remember { mutableStateOf(false) }
            val scope = rememberCoroutineScope()

            LaunchedEffect(Unit) {
                withContext(Dispatchers.IO) {
                    System.loadLibrary("kotojp_core")
                    val opened = KotoJpCore.open(File(filesDir, "kotojp.db").absolutePath)
                    if (opened.vocabCount() == 0 || opened.getSetting("vocab_dataset_version") != vocabDatasetVersion()) {
                        val vocabJson = assets.open("vocab_data.json").bufferedReader(Charsets.UTF_8).use { it.readText() }
                        opened.importVocabJson(vocabJson)
                        opened.setSetting("vocab_dataset_version", vocabDatasetVersion())
                    }
                    if (opened.dictCount() == 0 || opened.kanjiCount() == 0 || opened.getSetting("dict_pack_version") != dictPackVersion()) {
                        val dictGz = assets.open("dict_core.json.gz").use { it.readBytes() }
                        val kanjiGz = assets.open("kanji_joyo.json.gz").use { it.readBytes() }
                        opened.importDictionaryPackGzip(dictGz)
                        opened.importKanjiPackGzip(kanjiGz)
                        opened.setSetting("dict_pack_version", dictPackVersion())
                    }
                    dark = opened.getSetting("theme_mode") == "dark"
                    core = opened
                    result = opened.quickLookup(query, 0, 12, 0)
                }
            }

            LaunchedEffect(query) {
                val c = core ?: return@LaunchedEffect
                result = withContext(Dispatchers.IO) { c.quickLookup(query, 0, 12, 0) }
            }

            KotoTheme(darkTheme = dark) {
                val sheetState = rememberModalBottomSheetState(skipPartiallyExpanded = true)
                ModalBottomSheet(onDismissRequest = { finish() }, sheetState = sheetState) {
                    Column(
                        modifier = Modifier
                            .fillMaxWidth()
                            .navigationBarsPadding()
                            .verticalScroll(rememberScrollState())
                            .padding(horizontal = 20.dp, vertical = 8.dp),
                        verticalArrangement = Arrangement.spacedBy(10.dp)
                    ) {
                        Text("Tra nhanh KotoJP", fontWeight = FontWeight.Bold, fontSize = 18.sp)
                        OutlinedTextField(
                            value = query,
                            onValueChange = { query = it },
                            placeholder = { Text("Kanji, Kana, Romaji, Anh, Việt...") },
                            singleLine = true,
                            modifier = Modifier.fillMaxWidth()
                        )
                        result?.deinflections?.firstOrNull()?.let { d ->
                            Surface(
                                color = MaterialTheme.colorScheme.primaryContainer,
                                shape = RoundedCornerShape(10.dp)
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
                        if (toast.isNotBlank()) {
                            Text(toast, fontSize = 12.5.sp, color = MaterialTheme.colorScheme.primary, fontWeight = FontWeight.Bold)
                        }
                        val entries = result?.entries.orEmpty()
                        if (entries.isEmpty()) {
                            Text("Không tìm thấy từ phù hợp.", color = MaterialTheme.colorScheme.onSurfaceVariant)
                        } else {
                            entries.take(6).forEach { e: DictEntry ->
                                Card(
                                    colors = CardDefaults.cardColors(containerColor = MaterialTheme.colorScheme.surfaceVariant),
                                    shape = RoundedCornerShape(14.dp),
                                    modifier = Modifier.fillMaxWidth()
                                ) {
                                    Column(modifier = Modifier.padding(12.dp), verticalArrangement = Arrangement.spacedBy(4.dp)) {
                                        Row(
                                            modifier = Modifier.fillMaxWidth(),
                                            horizontalArrangement = Arrangement.SpaceBetween,
                                            verticalAlignment = Alignment.CenterVertically
                                        ) {
                                            Text("${e.kanji}  (${e.hiragana})", fontWeight = FontWeight.Bold, fontSize = 16.sp, modifier = Modifier.weight(1f))
                                            Text(if (e.level == "EXP") "Mở rộng" else e.level, fontSize = 11.sp, fontWeight = FontWeight.SemiBold, color = MaterialTheme.colorScheme.primary)
                                        }
                                        val m = e.meaningVi.ifBlank { e.meaningEn }
                                        Text(m, fontSize = 13.5.sp, fontWeight = FontWeight.Medium)
                                        if (e.meaningVi.isNotBlank() && e.meaningEn.isNotBlank()) {
                                            Text("EN: ${e.meaningEn}", fontSize = 12.sp, color = MaterialTheme.colorScheme.onSurfaceVariant)
                                        }
                                        Row(horizontalArrangement = Arrangement.spacedBy(8.dp)) {
                                            OutlinedButton(onClick = {
                                                if (ttsReady) {
                                                    tts?.setSpeechRate(0.95f)
                                                    tts?.speak(e.hiragana.ifBlank { e.kanji }, TextToSpeech.QUEUE_FLUSH, null, "ql_${System.currentTimeMillis()}")
                                                }
                                            }) {
                                                Icon(painterResource(R.drawable.ic_ui_speaker), contentDescription = null, modifier = Modifier.size(16.dp))
                                                Text(" Nghe", fontSize = 12.sp)
                                            }
                                            if (!e.isInSrs) {
                                                Button(onClick = {
                                                    val c = core ?: return@Button
                                                    scope.launch {
                                                        withContext(Dispatchers.IO) { c.mineDictEntryToSrs(e.id) }
                                                        toast = "Đã thêm '${e.kanji}' vào thẻ ôn SRS!"
                                                        result = withContext(Dispatchers.IO) { c.quickLookup(query, 0, 12, 0) }
                                                    }
                                                }) {
                                                    Icon(painterResource(R.drawable.ic_ui_plus), contentDescription = null, modifier = Modifier.size(16.dp))
                                                    Text(" Thêm SRS", fontSize = 12.sp)
                                                }
                                            }
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
            }
        }
    }

    override fun onInit(status: Int) {
        if (status == TextToSpeech.SUCCESS) {
            val res = tts?.setLanguage(Locale.JAPANESE)
            ttsReady = res != TextToSpeech.LANG_MISSING_DATA && res != TextToSpeech.LANG_NOT_SUPPORTED
        }
    }

    override fun onDestroy() {
        tts?.stop()
        tts?.shutdown()
        try {
            core?.close()
        } catch (_: Exception) {
        }
        core = null
        super.onDestroy()
    }
}
