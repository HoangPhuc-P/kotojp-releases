package vn.kotojp.app

import android.app.Application
import android.speech.tts.TextToSpeech
import androidx.lifecycle.AndroidViewModel
import androidx.lifecycle.viewModelScope
import vn.kotojp.app.update.ApkInstaller
import vn.kotojp.app.update.GithubAppUpdater
import vn.kotojp.app.update.UpdateCheckResult
import vn.kotojp.app.update.UpdateUiState
import vn.kotojp.app.worker.SrsReminderWorker
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.flow.MutableStateFlow
import kotlinx.coroutines.flow.StateFlow
import kotlinx.coroutines.flow.asStateFlow
import kotlinx.coroutines.launch
import kotlinx.coroutines.withContext
import uniffi.kotojp_core.AssistantReply
import uniffi.kotojp_core.ConfusablePair
import uniffi.kotojp_core.ConjugationItem
import uniffi.kotojp_core.DashboardStats
import uniffi.kotojp_core.HandwritingCandidate
import uniffi.kotojp_core.KanjiEntry
import uniffi.kotojp_core.LessonSummary
import uniffi.kotojp_core.KotoJpCore
import uniffi.kotojp_core.PitchMora
import uniffi.kotojp_core.QuizQuestion
import uniffi.kotojp_core.ReviewRating
import uniffi.kotojp_core.RubySegment
import uniffi.kotojp_core.SchedulePreview
import uniffi.kotojp_core.StrokePoint
import uniffi.kotojp_core.VocabEntry
import uniffi.kotojp_core.computePitchAccent
import uniffi.kotojp_core.conjugateWord
import uniffi.kotojp_core.parseFurigana
import uniffi.kotojp_core.romajiToKana
import java.io.File
import java.net.Inet4Address
import java.net.NetworkInterface
import java.util.Locale

data class UiState(
    val ready: Boolean = false,
    val darkMode: Boolean = false,
    val dailyGoal: Int = 20,
    val onboardingDone: Boolean = false,
    val showRomaji: Boolean = true,
    val stats: DashboardStats? = null,
    val lessons: List<LessonSummary> = emptyList(),
    val vocabResults: List<VocabEntry> = emptyList(),
    val confusablePairs: List<ConfusablePair> = emptyList(),
    val kanjiList: List<KanjiEntry> = emptyList(),
    val dueCards: List<VocabEntry> = emptyList(),
    val dueSessionId: Int = 0,
    val leechWords: List<VocabEntry> = emptyList(),
    val lanServerAddr: String? = null,
    val syncStatus: String = "",
    val savedPeerAddr: String = "",
    val updateState: UpdateUiState = UpdateUiState.Idle
)

class KotoJpViewModel(app: Application) : AndroidViewModel(app), TextToSpeech.OnInitListener {
    private lateinit var core: KotoJpCore
    private var tts: TextToSpeech? = null
    private var ttsReady = false

    private val _ui = MutableStateFlow(UiState())
    val ui: StateFlow<UiState> = _ui.asStateFlow()

    init {
        System.loadLibrary("kotojp_core")
        ApkInstaller.cleanupUpdateCache(app)
        tts = TextToSpeech(app, this)
        viewModelScope.launch(Dispatchers.IO) {
            val dbFile = File(app.filesDir, "kotojp.db")
            val legacyDb = File(app.filesDir, "nihongo.db")
            // Silent migration from legacy DB filename so progress is preserved
            if (!dbFile.exists() && legacyDb.exists()) {
                try {
                    legacyDb.copyTo(dbFile, overwrite = false)
                } catch (_: Exception) {}
            }
            core = KotoJpCore.open(dbFile.absolutePath)
            val vocabDatasetVersion = "2026-12-23-v2.8.0"
            if (core.vocabCount() == 0 || core.getSetting("vocab_dataset_version") != vocabDatasetVersion) {
                val vocabJson = app.assets.open("vocab_data.json").bufferedReader().use { it.readText() }
                core.importVocabJson(vocabJson)
                core.setSetting("vocab_dataset_version", vocabDatasetVersion)
            }
            if (core.kanjiCount() == 0) {
                val kanjiJson = app.assets.open("kanji_n3_soumatome.json").bufferedReader().use { it.readText() }
                core.importKanjiJson(kanjiJson)
            }
            val dark = (core.getSetting("theme_mode") ?: core.getSetting("dark_mode")?.let { if (it == "true") "dark" else "light" }) == "dark"
            val dailyGoal = core.getSetting("daily_goal")?.toIntOrNull()?.takeIf { it > 0 } ?: 20
            val onboardingDone = core.getSetting("onboarding_done") == "true"
            val showRomaji = core.getSetting("show_romaji") != "false"
            val lastPeer = core.getSetting("last_peer_addr") ?: ""
            _ui.value = _ui.value.copy(
                dailyGoal = dailyGoal,
                onboardingDone = onboardingDone,
                showRomaji = showRomaji,
                savedPeerAddr = lastPeer
            )
            refreshAll(dark)
            SrsReminderWorker.scheduleDaily(app)
        }
    }

    override fun onInit(status: Int) {
        if (status == TextToSpeech.SUCCESS) {
            tts?.language = Locale.JAPANESE
            ttsReady = true
        }
    }

    fun speak(text: String, slow: Boolean = false) {
        if (!ttsReady || text.isBlank()) return
        tts?.setSpeechRate(if (slow) 0.7f else 0.95f)
        tts?.speak(text, TextToSpeech.QUEUE_FLUSH, null, "ng_${System.currentTimeMillis()}")
    }

    fun toggleDarkMode() {
        val next = !_ui.value.darkMode
        _ui.value = _ui.value.copy(darkMode = next)
        viewModelScope.launch(Dispatchers.IO) {
            core.setSetting("theme_mode", if (next) "dark" else "light")
        }
    }

    fun setDailyGoal(goal: Int) {
        val cleanGoal = goal.coerceAtLeast(5)
        _ui.value = _ui.value.copy(dailyGoal = cleanGoal, onboardingDone = true)
        viewModelScope.launch(Dispatchers.IO) {
            core.setSetting("daily_goal", cleanGoal.toString())
            core.setSetting("onboarding_done", "true")
        }
    }

    fun toggleShowRomaji() {
        val next = !_ui.value.showRomaji
        _ui.value = _ui.value.copy(showRomaji = next)
        viewModelScope.launch(Dispatchers.IO) {
            core.setSetting("show_romaji", if (next) "true" else "false")
        }
    }

    fun loadLeechCards() {
        viewModelScope.launch(Dispatchers.IO) {
            val leeches = core.getLeechWords(20)
            _ui.value = _ui.value.copy(
                dueCards = leeches,
                dueSessionId = _ui.value.dueSessionId + 1
            )
        }
    }

    private fun refreshAll(darkOverride: Boolean? = null) {
        val stats = core.getDashboardStats()
        val lessons = core.getLessonSummaries()
        val vocab = core.searchVocab("", -1, 0, 120)
        val pairs = core.listConfusablePairs("")
        val kanji = core.listKanji("", -1, 350)
        val due = core.getDueCards(-1, 20, 40)
        val leeches = core.getLeechWords(15)
        _ui.value = _ui.value.copy(
            ready = true,
            darkMode = darkOverride ?: _ui.value.darkMode,
            stats = stats,
            lessons = lessons,
            vocabResults = vocab,
            confusablePairs = pairs,
            kanjiList = kanji,
            dueCards = due,
            leechWords = leeches
        )
    }

    fun searchVocab(query: String, lesson: Int, status: Int) {
        viewModelScope.launch(Dispatchers.IO) {
            val res = core.searchVocab(query, lesson, status, 120)
            _ui.value = _ui.value.copy(vocabResults = res)
        }
    }

    fun filterPairs(query: String) {
        viewModelScope.launch(Dispatchers.IO) {
            val res = core.listConfusablePairs(query)
            _ui.value = _ui.value.copy(confusablePairs = res)
        }
    }

    fun filterKanji(query: String) {
        viewModelScope.launch(Dispatchers.IO) {
            val res = core.listKanji(query, -1, 350)
            _ui.value = _ui.value.copy(kanjiList = res)
        }
    }

    fun toggleFavorite(vocabId: String) {
        viewModelScope.launch(Dispatchers.IO) {
            core.toggleFavorite(vocabId)
            refreshAll()
        }
    }

    fun toggleMastered(vocabId: String) {
        viewModelScope.launch(Dispatchers.IO) {
            core.toggleMastered(vocabId)
            refreshAll()
        }
    }

    fun loadDueCards(lessonFilter: Int = -1) {
        viewModelScope.launch(Dispatchers.IO) {
            val due = core.getDueCards(lessonFilter, 25, 45)
            _ui.value = _ui.value.copy(
                dueCards = due,
                dueSessionId = _ui.value.dueSessionId + 1
            )
        }
    }

    suspend fun previewSchedule(vocabId: String): SchedulePreview = withContext(Dispatchers.IO) {
        core.previewCardSchedule(vocabId)
    }

    fun submitReview(vocabId: String, rating: ReviewRating, durationMs: Long = 2000L) {
        viewModelScope.launch(Dispatchers.IO) {
            core.submitReview(vocabId, rating, durationMs)
            refreshAll()
        }
    }

    suspend fun getWordDetails(v: VocabEntry): Triple<List<RubySegment>, List<PitchMora>, List<ConjugationItem>> =
        withContext(Dispatchers.IO) {
            Triple(
                parseFurigana(v.kanji, v.hiragana),
                computePitchAccent(v.hiragana, v.pitchAccent),
                conjugateWord(v.kanji, v.hiragana, v.wordType)
            )
        }

    suspend fun generateQuiz(lesson: Int, mode: String, count: Int): List<QuizQuestion> =
        withContext(Dispatchers.IO) { core.generateQuiz(lesson, mode, count) }

    suspend fun recognizeHandwriting(strokes: List<List<StrokePoint>>): List<HandwritingCandidate> =
        withContext(Dispatchers.IO) { core.recognizeHandwriting(strokes, 6) }

    suspend fun askAssistant(query: String): AssistantReply =
        withContext(Dispatchers.IO) { core.askOfflineAssistant(query) }

    fun toKana(romaji: String): String = romajiToKana(romaji, false)

    fun startLanSyncServer() {
        viewModelScope.launch(Dispatchers.IO) {
            try {
                val rawAddr = core.startLanSyncServer(47890u)
                val port = rawAddr.substringAfterLast(":", "47890")
                val localIp = getLocalLanIp()
                val displayAddr = if (localIp != null) "$localIp:$port" else rawAddr
                _ui.value = _ui.value.copy(
                    lanServerAddr = displayAddr,
                    syncStatus = "Đang mở cổng đồng bộ tại $displayAddr"
                )
            } catch (e: Exception) {
                _ui.value = _ui.value.copy(syncStatus = "Lỗi: ${e.message}")
            }
        }
    }

    private fun getLocalLanIp(): String? {
        return try {
            NetworkInterface.getNetworkInterfaces()?.toList()
                ?.filter { !it.isLoopback && it.isUp }
                ?.flatMap { it.inetAddresses.toList() }
                ?.firstOrNull { it is Inet4Address && !it.isLoopbackAddress }
                ?.hostAddress
        } catch (_: Exception) {
            null
        }
    }

    fun stopLanSyncServer() {
        viewModelScope.launch(Dispatchers.IO) {
            core.stopLanSyncServer()
            _ui.value = _ui.value.copy(lanServerAddr = null, syncStatus = "Đã tắt cổng đồng bộ")
        }
    }

    fun syncWithPeer(peerAddr: String) {
        viewModelScope.launch(Dispatchers.IO) {
            try {
                core.setSetting("last_peer_addr", peerAddr)
                _ui.value = _ui.value.copy(savedPeerAddr = peerAddr)
                val res = core.syncWithPeer(peerAddr)
                refreshAll()
                _ui.value = _ui.value.copy(
                    syncStatus = "Đồng bộ xong: ${res.cardsUpdated} thẻ cập nhật, ${res.logsAdded} lượt ôn mới"
                )
            } catch (e: Exception) {
                _ui.value = _ui.value.copy(syncStatus = "Lỗi đồng bộ: ${e.message}")
            }
        }
    }

    fun checkForUpdate() {
        val cur = _ui.value.updateState
        if (cur is UpdateUiState.Checking || cur is UpdateUiState.Downloading || cur is UpdateUiState.Verifying) {
            return
        }
        viewModelScope.launch(Dispatchers.IO) {
            _ui.value = _ui.value.copy(updateState = UpdateUiState.Checking)
            try {
                val res = GithubAppUpdater.checkLatestUpdate()
                _ui.value = _ui.value.copy(
                    updateState = when (res) {
                        is UpdateCheckResult.UpToDate -> UpdateUiState.UpToDate(res.currentVersion)
                        is UpdateCheckResult.Available -> UpdateUiState.Available(res.update)
                    }
                )
            } catch (e: Exception) {
                _ui.value = _ui.value.copy(
                    updateState = UpdateUiState.Error(e.message ?: "Không thể kiểm tra cập nhật.")
                )
            }
        }
    }

    fun downloadAndVerifyUpdate(onReadyToInstall: (File) -> Unit) {
        val available = (_ui.value.updateState as? UpdateUiState.Available)?.update ?: return
        viewModelScope.launch(Dispatchers.IO) {
            _ui.value = _ui.value.copy(
                updateState = UpdateUiState.Downloading(
                    progress = 0f,
                    progressText = "0.0 / ${String.format(Locale.US, "%.1f MB", available.sizeBytes.toDouble() / (1024.0 * 1024.0))}",
                    stageText = "Đang tải phiên bản v${available.versionName}..."
                )
            )
            try {
                val apkFile = GithubAppUpdater.downloadAndVerifyApk(
                    context = getApplication(),
                    update = available,
                    onProgress = { read, total ->
                        val ratio = if (total > 0L) (read.toFloat() / total.toFloat()).coerceIn(0f, 1f) else 0f
                        val readMb = read.toDouble() / (1024.0 * 1024.0)
                        val totalMb = total.toDouble() / (1024.0 * 1024.0)
                        _ui.value = _ui.value.copy(
                            updateState = UpdateUiState.Downloading(
                                progress = ratio,
                                progressText = String.format(Locale.US, "%.1f / %.1f MB", readMb, totalMb),
                                stageText = "Đang tải phiên bản v${available.versionName}..."
                            )
                        )
                    },
                    onStage = { stage ->
                        _ui.value = _ui.value.copy(
                            updateState = UpdateUiState.Verifying(stage)
                        )
                    }
                )
                _ui.value = _ui.value.copy(updateState = UpdateUiState.Available(available))
                withContext(Dispatchers.Main) {
                    onReadyToInstall(apkFile)
                }
            } catch (e: Exception) {
                _ui.value = _ui.value.copy(
                    updateState = UpdateUiState.Error(e.message ?: "Không thể tải bản cập nhật.")
                )
            }
        }
    }

    suspend fun exportBackup(): String = withContext(Dispatchers.IO) { core.exportBackupJson() }

    fun importBackup(json: String) {
        viewModelScope.launch(Dispatchers.IO) {
            try {
                val res = core.importBackupJson(json)
                refreshAll()
                _ui.value = _ui.value.copy(syncStatus = "Đã nhập backup: ${res.cardsUpdated} thẻ cập nhật")
            } catch (e: Exception) {
                _ui.value = _ui.value.copy(syncStatus = "Lỗi nhập backup: ${e.message}")
            }
        }
    }

    fun importLegacyProgress(json: String) {
        viewModelScope.launch(Dispatchers.IO) {
            try {
                val count = core.importLegacyProgressJson(json)
                refreshAll()
                _ui.value = _ui.value.copy(syncStatus = "Đã nhập tiến độ cũ: $count từ")
            } catch (e: Exception) {
                _ui.value = _ui.value.copy(syncStatus = "Lỗi nhập tiến độ cũ: ${e.message}")
            }
        }
    }

    override fun onCleared() {
        tts?.stop()
        tts?.shutdown()
        super.onCleared()
    }
}
