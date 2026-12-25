package vn.kotojp.app

import android.app.Application
import android.speech.tts.TextToSpeech
import androidx.glance.appwidget.updateAll
import androidx.lifecycle.AndroidViewModel
import androidx.lifecycle.viewModelScope
import kotlinx.coroutines.CancellationException
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.Job
import kotlinx.coroutines.delay
import kotlinx.coroutines.flow.MutableStateFlow
import kotlinx.coroutines.flow.StateFlow
import kotlinx.coroutines.flow.asStateFlow
import kotlinx.coroutines.flow.update
import kotlinx.coroutines.launch
import kotlinx.coroutines.withContext
import uniffi.kotojp_core.DashboardStats
import uniffi.kotojp_core.KotoJpCore
import uniffi.kotojp_core.LessonSummary
import uniffi.kotojp_core.QuizQuestion
import uniffi.kotojp_core.ReviewRating
import uniffi.kotojp_core.RubySegment
import uniffi.kotojp_core.SchedulePreview
import uniffi.kotojp_core.VocabEntry
import uniffi.kotojp_core.parseFurigana
import uniffi.kotojp_core.vocabDatasetVersion
import vn.kotojp.app.update.ApkInstaller
import vn.kotojp.app.update.GithubAppUpdater
import vn.kotojp.app.update.UpdateCheckResult
import vn.kotojp.app.update.UpdateUiState
import vn.kotojp.app.widget.KotoJpWidget
import vn.kotojp.app.worker.SrsReminderWorker
import java.io.File
import java.util.Locale

data class UiState(
    val ready: Boolean = false,
    val initError: String? = null,
    val darkMode: Boolean = false,
    val dailyGoal: Int = 20,
    val onboardingDone: Boolean = false,
    val showRomaji: Boolean = true,
    val remindersEnabled: Boolean = true,
    val stats: DashboardStats? = null,
    val lessons: List<LessonSummary> = emptyList(),
    val vocabResults: List<VocabEntry> = emptyList(),
    val dueCards: List<VocabEntry> = emptyList(),
    val dueSessionId: Int = 0,
    val activeLessonFilter: Int = -1,
    val leechWords: List<VocabEntry> = emptyList(),
    val canUndoReview: Boolean = false,
    val ttsMissingVoice: Boolean = false,
    val ttsNoticeDismissed: Boolean = false,
    val backupStatus: String = "",
    val backupIsError: Boolean = false,
    val updateState: UpdateUiState = UpdateUiState.Idle
)

class KotoJpViewModel(app: Application) : AndroidViewModel(app), TextToSpeech.OnInitListener {
    @Volatile
    private var core: KotoJpCore? = null
    private var tts: TextToSpeech? = null
    @Volatile
    private var ttsReady = false
    private var searchJob: Job? = null
    private var updateJob: Job? = null

    // Track active dictionary filters so favorite/mastered toggles never wipe them.
    private var lastQuery = ""
    private var lastLesson = -1
    private var lastStatus = 0

    private val _ui = MutableStateFlow(UiState())
    val ui: StateFlow<UiState> = _ui.asStateFlow()

    init {
        ApkInstaller.cleanupUpdateCache(app)
        tts = TextToSpeech(app, this)
        initCore()
    }

    fun retryInit() {
        _ui.update { it.copy(ready = false, initError = null) }
        initCore()
    }

    private fun initCore() {
        val app = getApplication<Application>()
        viewModelScope.launch(Dispatchers.IO) {
            try {
                System.loadLibrary("kotojp_core")
                val dbFile = File(app.filesDir, "kotojp.db")
                val legacyDb = File(app.filesDir, "nihongo.db")
                if (!dbFile.exists() && legacyDb.exists()) {
                    try {
                        legacyDb.copyTo(dbFile, overwrite = false)
                        val lWal = File(app.filesDir, "nihongo.db-wal")
                        val lShm = File(app.filesDir, "nihongo.db-shm")
                        if (lWal.exists()) lWal.copyTo(File(app.filesDir, "kotojp.db-wal"), overwrite = false)
                        if (lShm.exists()) lShm.copyTo(File(app.filesDir, "kotojp.db-shm"), overwrite = false)
                    } catch (_: Exception) {
                    }
                }
                val opened = KotoJpCore.open(dbFile.absolutePath)
                core = opened

                val datasetVer = vocabDatasetVersion()
                if (opened.vocabCount() == 0 || opened.getSetting("vocab_dataset_version") != datasetVer) {
                    val vocabJson = app.assets.open("vocab_data.json").bufferedReader(Charsets.UTF_8).use { it.readText() }
                    opened.importVocabJson(vocabJson)
                    opened.setSetting("vocab_dataset_version", datasetVer)
                }

                val dark = (opened.getSetting("theme_mode")
                    ?: opened.getSetting("dark_mode")?.let { if (it == "true") "dark" else "light" }) == "dark"
                val dailyGoal = opened.getSetting("daily_goal")?.toIntOrNull()?.takeIf { it > 0 } ?: 20
                val onboardingDone = opened.getSetting("onboarding_done") == "true"
                val showRomaji = opened.getSetting("show_romaji") != "false"
                val remindersEnabled = opened.getSetting("reminders_enabled") != "false"

                val stats = opened.getDashboardStats()
                val lessons = opened.getLessonSummaries()
                val vocab = opened.searchVocab("", -1, 0, 1000)
                val due = opened.getDueCards(-1, 20, 40)
                val leeches = opened.getLeechWords(30)

                _ui.update {
                    it.copy(
                        ready = true,
                        initError = null,
                        darkMode = dark,
                        dailyGoal = dailyGoal,
                        onboardingDone = onboardingDone,
                        showRomaji = showRomaji,
                        remindersEnabled = remindersEnabled,
                        stats = stats,
                        lessons = lessons,
                        vocabResults = vocab,
                        dueCards = due,
                        leechWords = leeches
                    )
                }
                if (remindersEnabled) {
                    SrsReminderWorker.scheduleDaily(app)
                } else {
                    SrsReminderWorker.cancelDaily(app)
                }
            } catch (e: CancellationException) {
                throw e
            } catch (e: Exception) {
                _ui.update {
                    it.copy(
                        ready = false,
                        initError = e.message ?: "Không thể khởi tạo dữ liệu học tập."
                    )
                }
            }
        }
    }

    override fun onInit(status: Int) {
        if (status == TextToSpeech.SUCCESS) {
            val res = tts?.setLanguage(Locale.JAPANESE)
            val ok = res != TextToSpeech.LANG_MISSING_DATA && res != TextToSpeech.LANG_NOT_SUPPORTED
            ttsReady = ok
            _ui.update { it.copy(ttsMissingVoice = !ok) }
        } else {
            ttsReady = false
            _ui.update { it.copy(ttsMissingVoice = true) }
        }
    }

    fun dismissTtsNotice() {
        _ui.update { it.copy(ttsNoticeDismissed = true) }
    }

    fun speak(text: String, slow: Boolean = false) {
        if (text.isBlank()) return
        if (!ttsReady) {
            _ui.update { it.copy(ttsMissingVoice = true, ttsNoticeDismissed = false) }
            return
        }
        tts?.setSpeechRate(if (slow) 0.7f else 0.95f)
        tts?.speak(text, TextToSpeech.QUEUE_FLUSH, null, "koto_${System.currentTimeMillis()}")
    }

    fun toggleDarkMode() {
        val next = !_ui.value.darkMode
        _ui.update { it.copy(darkMode = next) }
        val c = core ?: return
        viewModelScope.launch(Dispatchers.IO) {
            try {
                c.setSetting("theme_mode", if (next) "dark" else "light")
            } catch (e: CancellationException) {
                throw e
            } catch (_: Exception) {
            }
        }
    }

    fun setDailyGoal(goal: Int) {
        val cleanGoal = goal.coerceAtLeast(5)
        _ui.update { it.copy(dailyGoal = cleanGoal, onboardingDone = true) }
        val c = core ?: return
        viewModelScope.launch(Dispatchers.IO) {
            try {
                c.setSetting("daily_goal", cleanGoal.toString())
                c.setSetting("onboarding_done", "true")
            } catch (e: CancellationException) {
                throw e
            } catch (_: Exception) {
            }
        }
    }

    fun toggleShowRomaji() {
        val next = !_ui.value.showRomaji
        _ui.update { it.copy(showRomaji = next) }
        val c = core ?: return
        viewModelScope.launch(Dispatchers.IO) {
            try {
                c.setSetting("show_romaji", if (next) "true" else "false")
            } catch (e: CancellationException) {
                throw e
            } catch (_: Exception) {
            }
        }
    }

    fun setRemindersEnabled(enabled: Boolean) {
        val app = getApplication<Application>()
        _ui.update { it.copy(remindersEnabled = enabled) }
        if (enabled) {
            SrsReminderWorker.scheduleDaily(app)
        } else {
            SrsReminderWorker.cancelDaily(app)
        }
        val c = core ?: return
        viewModelScope.launch(Dispatchers.IO) {
            try {
                c.setSetting("reminders_enabled", if (enabled) "true" else "false")
            } catch (e: CancellationException) {
                throw e
            } catch (_: Exception) {
            }
        }
    }

    private fun refreshStatsAndSearch(c: KotoJpCore) {
        val stats = c.getDashboardStats()
        val lessons = c.getLessonSummaries()
        val leeches = c.getLeechWords(30)
        val vocab = c.searchVocab(lastQuery, lastLesson, lastStatus, 1000)
        _ui.update {
            it.copy(
                stats = stats,
                lessons = lessons,
                leechWords = leeches,
                vocabResults = vocab
            )
        }
    }

    private fun refreshStatsOnly(c: KotoJpCore) {
        val stats = c.getDashboardStats()
        val lessons = c.getLessonSummaries()
        val leeches = c.getLeechWords(30)
        _ui.update {
            it.copy(
                stats = stats,
                lessons = lessons,
                leechWords = leeches
            )
        }
    }

    fun searchVocab(query: String, lesson: Int, status: Int, immediate: Boolean = false) {
        lastQuery = query
        lastLesson = lesson
        lastStatus = status
        val c = core ?: return
        searchJob?.cancel()
        searchJob = viewModelScope.launch(Dispatchers.IO) {
            if (!immediate) delay(150)
            try {
                val res = c.searchVocab(query, lesson, status, 1000)
                _ui.update { it.copy(vocabResults = res) }
            } catch (e: CancellationException) {
                throw e
            } catch (_: Exception) {
            }
        }
    }

    fun toggleFavorite(vocabId: String) {
        val c = core ?: return
        viewModelScope.launch(Dispatchers.IO) {
            try {
                val fav = c.toggleFavorite(vocabId)
                // Update active flashcard queue in-place without hijacking the session!
                _ui.update { st ->
                    st.copy(
                        dueCards = st.dueCards.map { card ->
                            if (card.id == vocabId) card.copy(isFavorite = fav) else card
                        }
                    )
                }
                refreshStatsAndSearch(c)
            } catch (e: CancellationException) {
                throw e
            } catch (_: Exception) {
            }
        }
    }

    fun toggleMastered(vocabId: String) {
        val c = core ?: return
        viewModelScope.launch(Dispatchers.IO) {
            try {
                c.toggleMastered(vocabId)
                refreshStatsAndSearch(c)
            } catch (e: CancellationException) {
                throw e
            } catch (_: Exception) {
            }
        }
    }

    fun loadDueCards(lessonFilter: Int = -1) {
        val c = core ?: return
        viewModelScope.launch(Dispatchers.IO) {
            try {
                c.clearReviewUndo()
                val due = c.getDueCards(lessonFilter, 25, 45)
                _ui.update {
                    it.copy(
                        dueCards = due,
                        activeLessonFilter = lessonFilter,
                        dueSessionId = it.dueSessionId + 1,
                        canUndoReview = false
                    )
                }
            } catch (e: CancellationException) {
                throw e
            } catch (_: Exception) {
            }
        }
    }

    /** Load due cards for a lesson, falling back to free-practice cards when `due == 0`. */
    fun loadLessonPracticeCards(lesson: Int) {
        val c = core ?: return
        viewModelScope.launch(Dispatchers.IO) {
            try {
                c.clearReviewUndo()
                val due = c.getDueCards(lesson, 25, 45)
                val cards = due.ifEmpty { c.getLessonPracticeCards(lesson, 40) }
                _ui.update {
                    it.copy(
                        dueCards = cards,
                        activeLessonFilter = lesson,
                        dueSessionId = it.dueSessionId + 1,
                        canUndoReview = false
                    )
                }
            } catch (e: CancellationException) {
                throw e
            } catch (_: Exception) {
            }
        }
    }

    fun loadLeechCards() {
        val c = core ?: return
        viewModelScope.launch(Dispatchers.IO) {
            try {
                c.clearReviewUndo()
                val leeches = c.getLeechWords(30)
                _ui.update {
                    it.copy(
                        dueCards = leeches,
                        activeLessonFilter = -1,
                        dueSessionId = it.dueSessionId + 1,
                        canUndoReview = false
                    )
                }
            } catch (e: CancellationException) {
                throw e
            } catch (_: Exception) {
            }
        }
    }

    fun shuffleRemainingDueCards(fromIndex: Int) {
        _ui.update { st ->
            if (fromIndex >= st.dueCards.size) return@update st
            val head = st.dueCards.subList(0, fromIndex)
            val tail = st.dueCards.subList(fromIndex, st.dueCards.size).shuffled()
            st.copy(dueCards = head + tail)
        }
    }

    suspend fun previewSchedule(vocabId: String): SchedulePreview? = withContext(Dispatchers.IO) {
        core?.previewCardSchedule(vocabId)
    }

    /**
     * Record a review WITHOUT replacing `dueCards` (fixes skipping every 2nd card
     * and preserves active lesson/leech sessions!).
     */
    fun submitReview(vocabId: String, rating: ReviewRating, durationMs: Long) {
        val c = core ?: return
        viewModelScope.launch(Dispatchers.IO) {
            try {
                c.submitReview(vocabId, rating, durationMs.coerceIn(0L, 120_000L))
                _ui.update { it.copy(canUndoReview = c.canUndoReview()) }
                refreshStatsOnly(c)
                try {
                    KotoJpWidget().updateAll(getApplication())
                } catch (_: Exception) {
                }
            } catch (e: CancellationException) {
                throw e
            } catch (_: Exception) {
            }
        }
    }

    fun undoLastReview(onDone: (Boolean) -> Unit = {}) {
        val c = core ?: return
        viewModelScope.launch(Dispatchers.IO) {
            var restored = false
            try {
                restored = c.undoLastReview() != null
                _ui.update { it.copy(canUndoReview = c.canUndoReview()) }
                if (restored) {
                    refreshStatsOnly(c)
                    try {
                        KotoJpWidget().updateAll(getApplication())
                    } catch (_: Exception) {
                    }
                }
            } catch (e: CancellationException) {
                throw e
            } catch (_: Exception) {
            }
            withContext(Dispatchers.Main) {
                onDone(restored)
            }
        }
    }

    fun submitQuizAnswer(vocabId: String, isCorrect: Boolean, durationMs: Long) {
        val c = core ?: return
        viewModelScope.launch(Dispatchers.IO) {
            try {
                c.submitQuizAnswer(vocabId, isCorrect, durationMs.coerceIn(0L, 120_000L))
                refreshStatsOnly(c)
                try {
                    KotoJpWidget().updateAll(getApplication())
                } catch (_: Exception) {
                }
            } catch (e: CancellationException) {
                throw e
            } catch (_: Exception) {
            }
        }
    }

    suspend fun getFurigana(v: VocabEntry): List<RubySegment> =
        withContext(Dispatchers.IO) { parseFurigana(v.kanji, v.hiragana) }

    suspend fun generateQuiz(lesson: Int, mode: String, count: Int): List<QuizQuestion> =
        withContext(Dispatchers.IO) { core?.generateQuiz(lesson, mode, count) ?: emptyList() }

    suspend fun exportBackupJson(): String? = withContext(Dispatchers.IO) {
        core?.exportBackupJson()
    }

    fun setBackupStatus(message: String, isError: Boolean = false) {
        _ui.update { it.copy(backupStatus = message, backupIsError = isError) }
    }

    fun importBackupJson(json: String) {
        val c = core ?: return
        viewModelScope.launch(Dispatchers.IO) {
            try {
                val msg = if (json.contains("\"cards\"")) {
                    val res = c.importBackupJson(json)
                    "Đã khôi phục ${res.cardsUpdated} thẻ và ${res.logsAdded} lượt ôn!"
                } else {
                    val count = c.importLegacyProgressJson(json)
                    "Đã nhập tiến độ cũ ($count mục)!"
                }
                refreshStatsAndSearch(c)
                _ui.update { it.copy(backupStatus = msg, backupIsError = false) }
            } catch (e: CancellationException) {
                throw e
            } catch (e: Exception) {
                _ui.update {
                    it.copy(
                        backupStatus = "Lỗi khôi phục: ${e.message ?: "Tệp không hợp lệ"}",
                        backupIsError = true
                    )
                }
            }
        }
    }

    fun checkForUpdate() {
        val cur = _ui.value.updateState
        if (cur is UpdateUiState.Checking || cur is UpdateUiState.Downloading || cur is UpdateUiState.Verifying) {
            return
        }
        // Transition state synchronously before launch to prevent double-tap race.
        _ui.update { it.copy(updateState = UpdateUiState.Checking) }
        updateJob?.cancel()
        updateJob = viewModelScope.launch(Dispatchers.IO) {
            try {
                val res = GithubAppUpdater.checkLatestUpdate()
                _ui.update {
                    it.copy(
                        updateState = when (res) {
                            is UpdateCheckResult.UpToDate -> UpdateUiState.UpToDate(res.currentVersion)
                            is UpdateCheckResult.Available -> UpdateUiState.Available(res.update)
                        }
                    )
                }
            } catch (e: CancellationException) {
                throw e
            } catch (e: Exception) {
                _ui.update {
                    it.copy(
                        updateState = UpdateUiState.Error(e.message ?: "Không thể kiểm tra cập nhật.")
                    )
                }
            }
        }
    }

    fun downloadAndVerifyUpdate(onReadyToInstall: (File) -> Unit) {
        val cur = _ui.value.updateState
        if (cur is UpdateUiState.Downloading || cur is UpdateUiState.Verifying) return
        val available = (cur as? UpdateUiState.Available)?.update ?: return
        val totalMbStr = String.format(Locale.US, "%.1f MB", available.sizeBytes.toDouble() / (1024.0 * 1024.0))
        // Transition state synchronously before launching coroutine to guard against double taps.
        _ui.update {
            it.copy(
                updateState = UpdateUiState.Downloading(
                    progress = 0f,
                    progressText = "0.0 / $totalMbStr",
                    stageText = "Đang tải phiên bản v${available.versionName}..."
                )
            )
        }
        updateJob?.cancel()
        updateJob = viewModelScope.launch(Dispatchers.IO) {
            try {
                val apkFile = GithubAppUpdater.downloadAndVerifyApk(
                    context = getApplication(),
                    update = available,
                    onProgress = { read, total ->
                        val ratio = if (total > 0L) (read.toFloat() / total.toFloat()).coerceIn(0f, 1f) else 0f
                        val readMb = read.toDouble() / (1024.0 * 1024.0)
                        val totalMb = total.toDouble() / (1024.0 * 1024.0)
                        _ui.update {
                            it.copy(
                                updateState = UpdateUiState.Downloading(
                                    progress = ratio,
                                    progressText = String.format(Locale.US, "%.1f / %.1f MB", readMb, totalMb),
                                    stageText = "Đang tải phiên bản v${available.versionName}..."
                                )
                            )
                        }
                    },
                    onStage = { stage ->
                        _ui.update { it.copy(updateState = UpdateUiState.Verifying(stage)) }
                    },
                    isCancelled = { updateJob?.isCancelled == true }
                )
                _ui.update { it.copy(updateState = UpdateUiState.Available(available)) }
                withContext(Dispatchers.Main) {
                    onReadyToInstall(apkFile)
                }
            } catch (e: CancellationException) {
                throw e
            } catch (e: Exception) {
                _ui.update {
                    it.copy(
                        updateState = UpdateUiState.Error(e.message ?: "Không thể tải bản cập nhật.")
                    )
                }
            }
        }
    }

    override fun onCleared() {
        searchJob?.cancel()
        updateJob?.cancel()
        tts?.stop()
        tts?.shutdown()
        try {
            core?.close()
        } catch (_: Exception) {
        }
        core = null
        super.onCleared()
    }
}
