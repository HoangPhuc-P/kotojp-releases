use crate::platform::{LanSyncSessionInfo, PlatformBridge, PlatformEvent};
use crate::theme::ThemeMode;
use kotojp_core::KotoJpCore;
use kotojp_core::models::{
    ConjugationRow, DailyStat, DashboardStats, DeinflectionMatch, DictEntry, KanjiInfo,
    LessonSummary, MaturityStats, QuizQuestion, ReviewRating, RubySegment, SchedulePreview,
    VocabEntry,
};
use rand::seq::SliceRandom;
use rand::thread_rng;
use std::sync::Arc;
use std::time::Instant;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum AppTab {
    Home,
    Dictionary,
    Practice,
    Courses,
    Stats,
}

impl AppTab {
    pub const ALL: [AppTab; 5] = [
        AppTab::Home,
        AppTab::Dictionary,
        AppTab::Practice,
        AppTab::Courses,
        AppTab::Stats,
    ];

    pub fn label(self) -> &'static str {
        match self {
            AppTab::Home => "Hôm nay",
            AppTab::Dictionary => "Tra cứu",
            AppTab::Practice => "Luyện tập",
            AppTab::Courses => "Khóa học",
            AppTab::Stats => "Thống kê",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PracticeSubMode {
    Flashcard,
    Quiz,
    Typing,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum UpdatePhase {
    Idle,
    Checking,
    UpToDate,
    Available,
    Downloading,
    Verifying,
    Testing,
    Installing,
    Error,
}

#[derive(Clone, Debug)]
pub struct UpdateUiState {
    pub current_version: String,
    pub phase: UpdatePhase,
    pub latest_version: String,
    pub size_bytes: u64,
    pub release_notes: String,
    pub verified: bool,
    pub percent: u8,
    pub downloaded: u64,
    pub total: u64,
    pub message: String,
}

impl Default for UpdateUiState {
    fn default() -> Self {
        Self {
            current_version: env!("CARGO_PKG_VERSION").into(),
            phase: UpdatePhase::Idle,
            latest_version: String::new(),
            size_bytes: 0,
            release_notes: String::new(),
            verified: false,
            percent: 0,
            downloaded: 0,
            total: 0,
            message: String::new(),
        }
    }
}

#[derive(Clone, Debug)]
pub struct VocabDetailCache {
    pub vocab_id: String,
    pub rubies: Vec<RubySegment>,
}

pub struct KotoUiState {
    pub core: Arc<KotoJpCore>,
    pub active_tab: AppTab,
    pub theme_mode: ThemeMode,
    pub daily_goal: i32,
    pub onboarding_done: bool,
    pub show_romaji: bool,
    pub fsrs_retention: f64,
    pub new_cards_per_day: i32,
    pub auto_speak_on_flip: bool,
    pub global_hotkey_enabled: bool,

    pub stats: DashboardStats,
    pub lessons: Vec<LessonSummary>,
    pub custom_vocab_count: i32,
    pub forecast_14d: Vec<DailyStat>,
    pub maturity: MaturityStats,

    // Dictionary tab (unified 23k N5–N1 + N3 + Mined)
    pub search_query: String,
    pub dict_source_filter: i32, // 0=All, 1=N3, 2=Extended N5-N1, 3=Mined
    pub dict_limit: i32,
    pub dict_deinflections: Vec<DeinflectionMatch>,
    pub dict_entries: Vec<DictEntry>,
    pub selected_dict_entry: Option<DictEntry>,
    pub selected_kanji_breakdown: Vec<KanjiInfo>,
    pub active_kanji_detail: Option<KanjiInfo>,
    pub active_kanji_compounds: Vec<DictEntry>,
    pub selected_conjugations: Vec<ConjugationRow>,
    pub show_conjugations: bool,
    pub selected_user_note: String,
    pub search_history: Vec<String>,
    pub lesson_filter: i32,
    pub lesson_picker_open: bool,
    pub status_filter: i32, // 0=All, 1=Fav, 2=Due, 3=Mastered
    pub vocab_results: Vec<VocabEntry>,
    pub selected_vocab: Option<VocabEntry>,
    pub detail_cache: Option<VocabDetailCache>,

    // Practice tab
    pub practice_mode: PracticeSubMode,
    pub fc_lesson_filter: i32, // -1=All, 0=Mined, 1..20=Lesson
    pub fc_lesson_picker_open: bool,
    pub fc_queue: Vec<VocabEntry>,
    pub fc_index: usize,
    pub fc_flipped: bool,
    pub fc_card_shown_at: Instant,
    pub fc_preview: Option<SchedulePreview>,
    pub fc_session_correct: usize,
    pub fc_session_total: usize,
    pub fc_rating_history: Vec<bool>,
    pub fc_current_note: String,
    pub can_undo_fc: bool,

    // Typing (Active Recall) state
    pub typing_input_raw: String,
    pub typing_input_kana: String,
    pub typing_submitted: bool,
    pub typing_is_correct: bool,

    pub quiz_mode: String, // "meaning" | "reading" | "listening" | "fill_blank"
    pub quiz_lesson_filter: i32,
    pub quiz_lesson_picker_open: bool,
    pub quiz_questions: Vec<QuizQuestion>,
    pub quiz_index: usize,
    pub quiz_score: usize,
    pub quiz_chosen_idx: Option<usize>,
    pub quiz_question_shown_at: Instant,

    // Stats, Backup, LAN QR Sync & Update
    pub leeches: Vec<VocabEntry>,
    pub tts_notice: Option<String>,
    pub backup_status: String,
    pub backup_is_error: bool,
    pub lan_sync_session: Option<LanSyncSessionInfo>,
    pub lan_sync_status: String,
    pub lan_sync_is_error: bool,
    pub update: UpdateUiState,

    // Quick Dictionary 2.0 (Spotlight) overlay
    pub spotlight_open: bool,
    pub spotlight_just_opened: bool,
    pub spotlight_query: String,
    pub spotlight_deinflections: Vec<DeinflectionMatch>,
    pub spotlight_results: Vec<DictEntry>,
    pub spotlight_selected_idx: usize,
    pub spotlight_selected_kanji: Vec<KanjiInfo>,
    pub spotlight_note_saved_toast: String,
}

impl KotoUiState {
    pub fn new(core: Arc<KotoJpCore>, app_version: String) -> Self {
        let theme_str = core
            .get_setting("theme_mode".into())
            .ok()
            .flatten()
            .unwrap_or_else(|| "light".into());
        let theme_mode = if theme_str == "dark" {
            ThemeMode::Dark
        } else {
            ThemeMode::Light
        };

        let daily_goal = core
            .get_setting("daily_goal".into())
            .ok()
            .flatten()
            .and_then(|s| s.parse::<i32>().ok())
            .filter(|&g| g > 0)
            .unwrap_or(20);

        let onboarding_done = core
            .get_setting("onboarding_done".into())
            .ok()
            .flatten()
            .map(|v| v == "true")
            .unwrap_or(false);

        let show_romaji = core
            .get_setting("show_romaji".into())
            .ok()
            .flatten()
            .map(|v| v != "false")
            .unwrap_or(true);

        let fsrs_retention = core
            .get_setting("fsrs_retention".into())
            .ok()
            .flatten()
            .and_then(|s| s.parse::<f64>().ok())
            .filter(|&r| (0.75..=0.97).contains(&r))
            .unwrap_or(0.90);

        let new_cards_per_day = core
            .get_setting("new_cards_per_day".into())
            .ok()
            .flatten()
            .and_then(|s| s.parse::<i32>().ok())
            .filter(|&n| n > 0)
            .unwrap_or(20);

        let auto_speak_on_flip = core
            .get_setting("auto_speak_on_flip".into())
            .ok()
            .flatten()
            .map(|v| v != "false")
            .unwrap_or(true);

        let global_hotkey_enabled = core
            .get_setting("global_hotkey_enabled".into())
            .ok()
            .flatten()
            .map(|v| v != "false")
            .unwrap_or(true);

        let stats = core.get_dashboard_stats().unwrap_or(DashboardStats {
            total_vocab: 0,
            total_lessons: 0,
            due_count: 0,
            new_count: 0,
            mastered_count: 0,
            favorite_count: 0,
            leech_count: 0,
            reviewed_today: 0,
            streak_days: 0,
            retention_rate: 0.0,
            heatmap_30d: vec![],
        });

        let lessons = core.get_lesson_summaries().unwrap_or_default();
        let custom_vocab_count = core.custom_vocab_count().unwrap_or(0);
        let forecast_14d = core.get_review_forecast(14).unwrap_or_default();
        let maturity = core.get_card_maturity_stats().unwrap_or(MaturityStats {
            new_count: 0,
            learning_count: 0,
            young_count: 0,
            mature_count: 0,
        });
        let vocab_results = core
            .search_vocab(String::new(), -1, 0, 1000)
            .unwrap_or_default();
        let selected_vocab = vocab_results.first().cloned();
        let dict_entries = core
            .quick_lookup(String::new(), 0, 100, 0)
            .map(|r| r.entries)
            .unwrap_or_default();
        let selected_dict_entry = dict_entries.first().cloned();
        let search_history = core.get_search_history(10).unwrap_or_default();
        let leeches = core.get_leech_words(30).unwrap_or_default();

        let mut st = Self {
            core,
            active_tab: AppTab::Home,
            theme_mode,
            daily_goal,
            onboarding_done,
            show_romaji,
            fsrs_retention,
            new_cards_per_day,
            auto_speak_on_flip,
            global_hotkey_enabled,
            stats,
            lessons,
            custom_vocab_count,
            forecast_14d,
            maturity,
            search_query: String::new(),
            dict_source_filter: 0,
            dict_limit: 100,
            dict_deinflections: vec![],
            dict_entries,
            selected_dict_entry,
            selected_kanji_breakdown: vec![],
            active_kanji_detail: None,
            active_kanji_compounds: vec![],
            selected_conjugations: vec![],
            show_conjugations: false,
            selected_user_note: String::new(),
            search_history,
            lesson_filter: -1,
            lesson_picker_open: false,
            status_filter: 0,
            vocab_results,
            selected_vocab,
            detail_cache: None,
            practice_mode: PracticeSubMode::Flashcard,
            fc_lesson_filter: -1,
            fc_lesson_picker_open: false,
            fc_queue: vec![],
            fc_index: 0,
            fc_flipped: false,
            fc_card_shown_at: Instant::now(),
            fc_preview: None,
            fc_session_correct: 0,
            fc_session_total: 0,
            fc_rating_history: vec![],
            fc_current_note: String::new(),
            can_undo_fc: false,
            typing_input_raw: String::new(),
            typing_input_kana: String::new(),
            typing_submitted: false,
            typing_is_correct: false,
            quiz_mode: "meaning".into(),
            quiz_lesson_filter: -1,
            quiz_lesson_picker_open: false,
            quiz_questions: vec![],
            quiz_index: 0,
            quiz_score: 0,
            quiz_chosen_idx: None,
            quiz_question_shown_at: Instant::now(),
            leeches,
            tts_notice: None,
            backup_status: String::new(),
            backup_is_error: false,
            lan_sync_session: None,
            lan_sync_status: String::new(),
            lan_sync_is_error: false,
            update: UpdateUiState {
                current_version: app_version,
                ..Default::default()
            },
            spotlight_open: false,
            spotlight_just_opened: false,
            spotlight_query: String::new(),
            spotlight_deinflections: vec![],
            spotlight_results: vec![],
            spotlight_selected_idx: 0,
            spotlight_selected_kanji: vec![],
            spotlight_note_saved_toast: String::new(),
        };

        st.rebuild_detail_cache();
        st.rebuild_dict_detail();
        st.start_flashcard_session(-1);
        st.start_quiz_session("meaning", None);
        st
    }

    pub fn toggle_theme(&mut self) {
        self.theme_mode = match self.theme_mode {
            ThemeMode::Light => ThemeMode::Dark,
            ThemeMode::Dark => ThemeMode::Light,
        };
        let val = if self.theme_mode == ThemeMode::Dark {
            "dark"
        } else {
            "light"
        };
        let _ = self.core.set_setting("theme_mode".into(), val.into());
    }

    pub fn set_daily_goal(&mut self, goal: i32) {
        self.daily_goal = goal.max(5);
        self.onboarding_done = true;
        let _ = self
            .core
            .set_setting("daily_goal".into(), self.daily_goal.to_string());
        let _ = self
            .core
            .set_setting("onboarding_done".into(), "true".into());
    }

    pub fn toggle_show_romaji(&mut self) {
        self.show_romaji = !self.show_romaji;
        let _ = self.core.set_setting(
            "show_romaji".into(),
            if self.show_romaji { "true" } else { "false" }.into(),
        );
    }

    pub fn refresh_stats(&mut self) {
        if let Ok(s) = self.core.get_dashboard_stats() {
            self.stats = s;
        }
        if let Ok(l) = self.core.get_lesson_summaries() {
            self.lessons = l;
        }
        if let Ok(lw) = self.core.get_leech_words(30) {
            self.leeches = lw;
        }
        if let Ok(c) = self.core.custom_vocab_count() {
            self.custom_vocab_count = c;
        }
        if let Ok(f) = self.core.get_review_forecast(14) {
            self.forecast_14d = f;
        }
        if let Ok(m) = self.core.get_card_maturity_stats() {
            self.maturity = m;
        }
    }

    pub fn set_fsrs_retention(&mut self, retention: f64) {
        self.fsrs_retention = retention.clamp(0.75, 0.97);
        let _ = self.core.set_setting(
            "fsrs_retention".into(),
            format!("{:.2}", self.fsrs_retention),
        );
        self.refresh_fc_preview();
    }

    pub fn set_new_cards_per_day(&mut self, n: i32) {
        self.new_cards_per_day = n.clamp(5, 100);
        let _ = self.core.set_setting(
            "new_cards_per_day".into(),
            self.new_cards_per_day.to_string(),
        );
    }

    pub fn toggle_auto_speak_on_flip(&mut self) {
        self.auto_speak_on_flip = !self.auto_speak_on_flip;
        let _ = self.core.set_setting(
            "auto_speak_on_flip".into(),
            if self.auto_speak_on_flip {
                "true"
            } else {
                "false"
            }
            .into(),
        );
    }

    pub fn toggle_global_hotkey(&mut self, platform: &dyn PlatformBridge) {
        self.global_hotkey_enabled = !self.global_hotkey_enabled;
        let _ = self.core.set_setting(
            "global_hotkey_enabled".into(),
            if self.global_hotkey_enabled {
                "true"
            } else {
                "false"
            }
            .into(),
        );
        platform.set_global_hotkey_enabled(self.global_hotkey_enabled);
    }

    pub fn reload_dict_lookup(&mut self) {
        if let Ok(res) = self.core.quick_lookup(
            self.search_query.clone(),
            self.dict_source_filter,
            self.dict_limit,
            0,
        ) {
            self.dict_deinflections = res.deinflections;
            self.dict_entries = res.entries;
            if let Some(cur) = &self.selected_dict_entry {
                if let Some(updated) = self.dict_entries.iter().find(|e| e.id == cur.id) {
                    self.selected_dict_entry = Some(updated.clone());
                } else {
                    self.selected_dict_entry = self.dict_entries.first().cloned();
                }
            } else {
                self.selected_dict_entry = self.dict_entries.first().cloned();
            }
            self.rebuild_dict_detail();
        }
    }

    pub fn select_dict_entry(&mut self, entry: DictEntry) {
        if let Some(vid) = &entry.vocab_id
            && let Ok(Some(v)) = self
                .vocab_results
                .iter()
                .find(|x| &x.id == vid)
                .cloned()
                .map(Ok::<_, ()>)
                .transpose()
        {
            self.selected_vocab = Some(v);
            self.rebuild_detail_cache();
        }
        self.selected_dict_entry = Some(entry);
        self.active_kanji_detail = None;
        self.active_kanji_compounds.clear();
        self.rebuild_dict_detail();
    }

    pub fn rebuild_dict_detail(&mut self) {
        let Some(entry) = self.selected_dict_entry.clone() else {
            self.selected_kanji_breakdown.clear();
            self.selected_conjugations.clear();
            self.selected_user_note.clear();
            return;
        };
        let mut combined_kanji = entry.kanji.clone();
        if combined_kanji.is_empty() {
            combined_kanji = entry.hiragana.clone();
        }
        self.selected_kanji_breakdown = self
            .core
            .lookup_kanji_breakdown(combined_kanji)
            .unwrap_or_default();
        self.selected_conjugations = kotojp_core::conjugate_word(
            entry.kanji.clone(),
            entry.hiragana.clone(),
            entry.pos_tags.clone(),
        );
        let note_id = entry.vocab_id.clone().unwrap_or_else(|| entry.id.clone());
        self.selected_user_note = self.core.get_user_note(note_id).unwrap_or_default();
        let rubies = kotojp_core::parse_furigana(entry.kanji.clone(), entry.hiragana.clone());
        self.detail_cache = Some(VocabDetailCache {
            vocab_id: entry.id,
            rubies,
        });
    }

    pub fn open_kanji_detail(&mut self, info: KanjiInfo) {
        let ch = info.character.clone();
        self.active_kanji_detail = Some(info);
        self.active_kanji_compounds = self.core.find_kanji_compounds(ch, 10).unwrap_or_default();
    }

    pub fn mine_entry_to_srs(&mut self, dict_id: &str) -> bool {
        if let Ok(mined) = self.core.mine_dict_entry_to_srs(dict_id.to_string()) {
            self.spotlight_note_saved_toast = format!("Đã thêm '{}' vào SRS!", mined.kanji);
            self.reload_vocab_search();
            self.reload_dict_lookup();
            self.refresh_stats();
            if let Some(sel) = self.spotlight_results.iter_mut().find(|e| e.id == dict_id) {
                sel.is_in_srs = true;
                sel.vocab_id = Some(mined.id.clone());
            }
            return true;
        }
        false
    }

    pub fn save_selected_user_note(&mut self, note: String) {
        if let Some(entry) = &self.selected_dict_entry {
            let note_id = entry.vocab_id.clone().unwrap_or_else(|| entry.id.clone());
            let _ = self.core.set_user_note(note_id, note.clone());
            self.selected_user_note = note;
        } else if let Some(v) = &self.selected_vocab {
            let _ = self.core.set_user_note(v.id.clone(), note.clone());
            self.selected_user_note = note;
        }
    }

    pub fn record_search_term(&mut self, q: &str) {
        let _ = self.core.record_search_history(q.to_string());
        self.search_history = self.core.get_search_history(10).unwrap_or_default();
    }

    pub fn clear_search_history(&mut self) {
        let _ = self.core.clear_search_history();
        self.search_history.clear();
    }

    pub fn update_typing_input(&mut self, raw: String) {
        self.typing_input_kana = kotojp_core::romaji_to_kana(raw.clone());
        self.typing_input_raw = raw;
    }

    pub fn submit_typing_answer(&mut self, platform: &dyn PlatformBridge) {
        if self.typing_submitted {
            return;
        }
        let Some(card) = self.fc_queue.get(self.fc_index).cloned() else {
            return;
        };
        let user_kana = self.typing_input_kana.trim().to_string();
        let user_raw = self.typing_input_raw.trim().to_string();
        if user_kana.is_empty() && user_raw.is_empty() {
            return;
        }
        let target_hira = card.hiragana.trim().split('/').next().unwrap_or("").trim();
        let is_correct =
            user_kana == target_hira || user_raw == card.kanji.trim() || user_raw == target_hira;
        self.typing_submitted = true;
        self.typing_is_correct = is_correct;
        let duration_ms = self.fc_card_shown_at.elapsed().as_millis().min(120_000) as i64;
        let _ = self.core.submit_review(
            card.id,
            if is_correct {
                ReviewRating::Good
            } else {
                ReviewRating::Again
            },
            duration_ms,
        );
        self.fc_session_total += 1;
        if is_correct {
            self.fc_session_correct += 1;
        }
        self.fc_rating_history.push(is_correct);
        self.can_undo_fc = self.core.can_undo_review();
        let speak = if card.hiragana.is_empty() {
            &card.kanji
        } else {
            &card.hiragana
        };
        platform.speak_japanese(speak, 1.0);
        self.refresh_stats();
    }

    pub fn next_typing_card(&mut self) {
        if self.fc_index < self.fc_queue.len() {
            self.fc_index += 1;
        }
        self.typing_input_raw.clear();
        self.typing_input_kana.clear();
        self.typing_submitted = false;
        self.typing_is_correct = false;
        self.fc_card_shown_at = Instant::now();
        self.refresh_fc_preview();
        self.refresh_fc_note();
    }

    pub fn refresh_fc_note(&mut self) {
        self.fc_current_note = self
            .fc_queue
            .get(self.fc_index)
            .and_then(|c| self.core.get_user_note(c.id.clone()).ok())
            .unwrap_or_default();
    }

    /// Smart lesson suggestions: prioritize lessons with due cards, then partially mastered, then order.
    pub fn suggested_lessons(&self, count: usize) -> Vec<LessonSummary> {
        let mut sorted = self.lessons.clone();
        sorted.sort_by(|a, b| {
            let a_incomplete = a.mastered < a.total;
            let b_incomplete = b.mastered < b.total;
            b.due
                .cmp(&a.due)
                .then_with(|| b_incomplete.cmp(&a_incomplete))
                .then_with(|| b.mastered.cmp(&a.mastered))
                .then_with(|| a.lesson.cmp(&b.lesson))
        });
        sorted.truncate(count);
        sorted
    }

    pub fn reload_vocab_search(&mut self) {
        if let Ok(res) = self.core.search_vocab(
            self.search_query.clone(),
            self.lesson_filter,
            self.status_filter,
            1000,
        ) {
            self.vocab_results = res;
            if let Some(cur) = &self.selected_vocab {
                if let Some(updated) = self.vocab_results.iter().find(|v| v.id == cur.id) {
                    self.selected_vocab = Some(updated.clone());
                } else {
                    self.selected_vocab = self.vocab_results.first().cloned();
                }
            } else {
                self.selected_vocab = self.vocab_results.first().cloned();
            }
            self.rebuild_detail_cache();
        }
    }

    pub fn reset_dict_filters(&mut self) {
        self.search_query.clear();
        self.dict_source_filter = 0;
        self.dict_limit = 100;
        self.lesson_filter = -1;
        self.status_filter = 0;
        self.lesson_picker_open = false;
        self.reload_vocab_search();
        self.reload_dict_lookup();
    }

    pub fn select_vocab(&mut self, vocab: VocabEntry) {
        self.selected_vocab = Some(vocab);
        self.rebuild_detail_cache();
    }

    pub fn open_vocab_in_dictionary(&mut self, vocab: VocabEntry) {
        self.search_query.clear();
        self.lesson_filter = -1;
        self.status_filter = 0;
        self.reload_vocab_search();
        self.select_vocab(vocab);
        self.active_tab = AppTab::Dictionary;
    }

    pub fn toggle_selected_favorite(&mut self) {
        if let Some(v) = &self.selected_vocab {
            let _ = self.core.toggle_favorite(v.id.clone());
            self.reload_vocab_search();
            self.refresh_stats();
        }
    }

    pub fn toggle_selected_mastered(&mut self) {
        if let Some(v) = &self.selected_vocab {
            let _ = self.core.toggle_mastered(v.id.clone());
            self.reload_vocab_search();
            self.refresh_stats();
        }
    }

    pub fn rebuild_detail_cache(&mut self) {
        let Some(v) = &self.selected_vocab else {
            self.detail_cache = None;
            return;
        };
        let rubies = kotojp_core::parse_furigana(v.kanji.clone(), v.hiragana.clone());
        self.detail_cache = Some(VocabDetailCache {
            vocab_id: v.id.clone(),
            rubies,
        });
    }

    pub fn start_flashcard_session(&mut self, lesson_filter: i32) {
        self.fc_lesson_filter = lesson_filter;
        self.fc_lesson_picker_open = false;
        let _ = self.core.clear_review_undo();
        self.fc_queue = self
            .core
            .get_due_cards(lesson_filter, self.new_cards_per_day, 40)
            .unwrap_or_default();
        self.fc_index = 0;
        self.fc_flipped = false;
        self.typing_input_raw.clear();
        self.typing_input_kana.clear();
        self.typing_submitted = false;
        self.typing_is_correct = false;
        self.fc_card_shown_at = Instant::now();
        self.fc_session_correct = 0;
        self.fc_session_total = 0;
        self.fc_rating_history.clear();
        self.can_undo_fc = false;
        self.refresh_fc_preview();
        self.refresh_fc_note();
    }

    /// Starts a flashcard session for a specific lesson, falling back to free practice cards
    /// when `due == 0` so clicking "Ôn lại bài" never opens an empty queue.
    pub fn start_lesson_practice_session(&mut self, lesson: i32) {
        self.fc_lesson_filter = lesson;
        self.fc_lesson_picker_open = false;
        let _ = self.core.clear_review_undo();
        let due = self.core.get_due_cards(lesson, 20, 40).unwrap_or_default();
        self.fc_queue = if due.is_empty() {
            self.core
                .get_lesson_practice_cards(lesson, 40)
                .unwrap_or_default()
        } else {
            due
        };
        self.fc_index = 0;
        self.fc_flipped = false;
        self.fc_card_shown_at = Instant::now();
        self.fc_session_correct = 0;
        self.fc_session_total = 0;
        self.fc_rating_history.clear();
        self.can_undo_fc = false;
        self.refresh_fc_preview();
        self.practice_mode = PracticeSubMode::Flashcard;
        self.active_tab = AppTab::Practice;
    }

    pub fn start_leech_flashcard_session(&mut self) {
        if self.leeches.is_empty() {
            self.start_flashcard_session(-1);
        } else {
            let _ = self.core.clear_review_undo();
            self.fc_lesson_filter = -1;
            self.fc_lesson_picker_open = false;
            self.fc_queue = self.leeches.clone();
            self.fc_index = 0;
            self.fc_flipped = false;
            self.fc_card_shown_at = Instant::now();
            self.fc_session_correct = 0;
            self.fc_session_total = 0;
            self.fc_rating_history.clear();
            self.can_undo_fc = false;
            self.refresh_fc_preview();
        }
        self.practice_mode = PracticeSubMode::Flashcard;
        self.active_tab = AppTab::Practice;
    }

    pub fn flip_flashcard(&mut self, platform: &dyn PlatformBridge) {
        if self.fc_index >= self.fc_queue.len() {
            return;
        }
        self.fc_flipped = !self.fc_flipped;
        if self.fc_flipped
            && self.auto_speak_on_flip
            && let Some(c) = self.fc_queue.get(self.fc_index)
        {
            let s = if c.hiragana.is_empty() {
                &c.kanji
            } else {
                &c.hiragana
            };
            platform.speak_japanese(s, 1.0);
        }
    }

    pub fn shuffle_flashcards(&mut self) {
        if self.fc_index < self.fc_queue.len() {
            self.fc_queue[self.fc_index..].shuffle(&mut thread_rng());
            self.fc_flipped = false;
            self.fc_card_shown_at = Instant::now();
            self.refresh_fc_preview();
        }
    }

    pub fn toggle_current_fc_favorite(&mut self) {
        if let Some(card) = self.fc_queue.get_mut(self.fc_index)
            && let Ok(fav) = self.core.toggle_favorite(card.id.clone())
        {
            card.is_favorite = fav;
            self.refresh_stats();
        }
    }

    pub fn submit_flashcard_rating(&mut self, rating: ReviewRating) {
        let Some(card) = self.fc_queue.get(self.fc_index).cloned() else {
            return;
        };
        let duration_ms = self.fc_card_shown_at.elapsed().as_millis().min(120_000) as i64;
        if self
            .core
            .submit_review(card.id, rating, duration_ms)
            .is_ok()
        {
            let passed = rating != ReviewRating::Again;
            self.fc_rating_history.push(passed);
            self.fc_session_total += 1;
            if passed {
                self.fc_session_correct += 1;
            }
            self.fc_index += 1;
            self.fc_flipped = false;
            self.fc_card_shown_at = Instant::now();
            self.can_undo_fc = self.core.can_undo_review();
            self.refresh_fc_preview();
            self.refresh_fc_note();
            self.refresh_stats();
        }
    }

    pub fn undo_flashcard(&mut self) {
        if self.fc_index == 0 || !self.can_undo_fc {
            return;
        }
        if let Ok(Some(_)) = self.core.undo_last_review() {
            self.fc_index = self.fc_index.saturating_sub(1);
            self.fc_session_total = self.fc_session_total.saturating_sub(1);
            if let Some(passed) = self.fc_rating_history.pop()
                && passed
            {
                self.fc_session_correct = self.fc_session_correct.saturating_sub(1);
            }
            self.fc_flipped = true;
            self.fc_card_shown_at = Instant::now();
            self.can_undo_fc = self.core.can_undo_review();
            self.refresh_fc_preview();
            self.refresh_fc_note();
            self.refresh_stats();
        }
    }

    pub fn refresh_fc_preview(&mut self) {
        self.fc_preview = self
            .fc_queue
            .get(self.fc_index)
            .and_then(|c| self.core.preview_card_schedule(c.id.clone()).ok());
    }

    pub fn start_quiz_session(&mut self, mode: &str, platform: Option<&dyn PlatformBridge>) {
        self.quiz_mode = mode.to_string();
        self.quiz_lesson_picker_open = false;
        self.quiz_questions = self
            .core
            .generate_quiz(self.quiz_lesson_filter, mode.to_string(), 10)
            .unwrap_or_default();
        self.quiz_index = 0;
        self.quiz_score = 0;
        self.quiz_chosen_idx = None;
        self.quiz_question_shown_at = Instant::now();
        if mode == "listening"
            && let Some(p) = platform
            && let Some(first) = self.quiz_questions.first()
        {
            p.speak_japanese(&first.prompt, 1.0);
        }
    }

    pub fn answer_quiz(&mut self, idx: usize) {
        if self.quiz_chosen_idx.is_some() {
            return;
        }
        if let Some(q) = self.quiz_questions.get(self.quiz_index).cloned()
            && idx < q.options.len()
        {
            self.quiz_chosen_idx = Some(idx);
            let is_correct = idx as i32 == q.correct_index;
            if is_correct {
                self.quiz_score += 1;
            }
            let duration_ms = self
                .quiz_question_shown_at
                .elapsed()
                .as_millis()
                .min(120_000) as i64;
            let _ = self
                .core
                .submit_quiz_answer(q.vocab_id, is_correct, duration_ms);
            self.refresh_stats();
        }
    }

    pub fn next_quiz_question(&mut self, platform: Option<&dyn PlatformBridge>) {
        if self.quiz_index < self.quiz_questions.len() {
            self.quiz_index += 1;
            self.quiz_chosen_idx = None;
            self.quiz_question_shown_at = Instant::now();
            if self.quiz_mode == "listening"
                && let Some(p) = platform
                && let Some(q) = self.quiz_questions.get(self.quiz_index)
            {
                p.speak_japanese(&q.prompt, 1.0);
            }
        }
    }

    pub fn open_spotlight(&mut self) {
        self.open_quick_lookup(None);
    }

    pub fn open_quick_lookup(&mut self, initial_query: Option<String>) {
        self.spotlight_open = true;
        self.spotlight_just_opened = true;
        self.spotlight_selected_idx = 0;
        self.spotlight_note_saved_toast.clear();
        self.search_history = self.core.get_search_history(10).unwrap_or_default();
        let q = initial_query.unwrap_or_default();
        self.update_spotlight_query(q);
    }

    pub fn update_spotlight_query(&mut self, q: String) {
        self.spotlight_query = q;
        self.spotlight_selected_idx = 0;
        self.spotlight_note_saved_toast.clear();
        if let Ok(res) = self
            .core
            .quick_lookup(self.spotlight_query.clone(), 0, 20, 0)
        {
            self.spotlight_deinflections = res.deinflections;
            self.spotlight_results = res.entries;
        } else {
            self.spotlight_deinflections.clear();
            self.spotlight_results.clear();
        }
        self.refresh_spotlight_kanji();
    }

    pub fn refresh_spotlight_kanji(&mut self) {
        self.spotlight_selected_kanji = self
            .spotlight_results
            .get(self.spotlight_selected_idx)
            .and_then(|e| self.core.lookup_kanji_breakdown(e.kanji.clone()).ok())
            .unwrap_or_default();
    }

    pub fn move_spotlight_selection(&mut self, delta: isize) {
        let len = self.spotlight_results.len();
        if len == 0 {
            self.spotlight_selected_idx = 0;
            self.spotlight_selected_kanji.clear();
            return;
        }
        let next = (self.spotlight_selected_idx as isize + delta).rem_euclid(len as isize);
        self.spotlight_selected_idx = next as usize;
        self.refresh_spotlight_kanji();
    }

    pub fn select_spotlight_entry(&mut self, entry: DictEntry) {
        if !self.spotlight_query.trim().is_empty() {
            let q = self.spotlight_query.clone();
            self.record_search_term(&q);
        }
        self.spotlight_open = false;
        self.search_query = entry.kanji.clone();
        self.dict_source_filter = 0;
        self.reload_dict_lookup();
        self.select_dict_entry(entry);
        self.active_tab = AppTab::Dictionary;
    }

    pub fn select_spotlight_vocab(&mut self, vocab: VocabEntry) {
        self.spotlight_open = false;
        self.select_vocab(vocab);
        self.active_tab = AppTab::Dictionary;
    }

    pub fn export_backup_via(&mut self, platform: &dyn PlatformBridge) {
        match self.core.export_backup_json() {
            Ok(json) => match platform.export_backup_dialog("kotojp_backup.kotojp", &json) {
                Ok(Some(_)) => {
                    self.backup_is_error = false;
                    self.backup_status = "Đã lưu tệp sao lưu thành công!".into();
                }
                Ok(None) => {}
                Err(e) => {
                    self.backup_is_error = true;
                    self.backup_status = format!("Không thể lưu tệp: {}", e);
                }
            },
            Err(e) => {
                self.backup_is_error = true;
                self.backup_status = format!("Không thể xuất dữ liệu: {}", e);
            }
        }
    }

    pub fn import_backup_via(&mut self, platform: &dyn PlatformBridge) {
        match platform.import_backup_dialog() {
            Ok(Some((name, txt))) => {
                let res = if name.ends_with(".kotojp") || txt.contains("\"cards\"") {
                    self.core.import_backup_json(txt).map(|r| {
                        format!(
                            "Đã khôi phục {} thẻ và {} lượt ôn!",
                            r.cards_updated, r.logs_added
                        )
                    })
                } else {
                    self.core
                        .import_legacy_progress_json(txt)
                        .map(|n| format!("Đã nhập tiến độ cũ ({} mục)!", n))
                };
                match res {
                    Ok(msg) => {
                        self.backup_is_error = false;
                        self.backup_status = msg;
                        self.can_undo_fc = self.core.can_undo_review();
                        self.reload_vocab_search();
                        self.refresh_stats();
                    }
                    Err(e) => {
                        self.backup_is_error = true;
                        self.backup_status = format!("Không thể khôi phục: {}", e);
                    }
                }
            }
            Ok(None) => {}
            Err(e) => {
                self.backup_is_error = true;
                self.backup_status = format!("Không thể mở tệp: {}", e);
            }
        }
    }

    pub fn apply_platform_event(&mut self, ev: PlatformEvent) {
        match ev {
            PlatformEvent::OpenSpotlight => self.open_spotlight(),
            PlatformEvent::OpenQuickLookup(q) => self.open_quick_lookup(q),
            PlatformEvent::LanSyncStarted(session) => {
                self.lan_sync_is_error = false;
                self.lan_sync_status =
                    "Mở KotoJP trên điện thoại → Thống kê → Quét QR đồng bộ PC.".into();
                self.lan_sync_session = Some(session);
            }
            PlatformEvent::LanSyncCompleted(msg) => {
                self.lan_sync_session = None;
                self.lan_sync_is_error = false;
                self.lan_sync_status = msg;
                self.reload_vocab_search();
                self.reload_dict_lookup();
                self.refresh_stats();
            }
            PlatformEvent::LanSyncError(err) => {
                self.lan_sync_is_error = true;
                self.lan_sync_status = err;
            }
            PlatformEvent::LanSyncStopped => {
                self.lan_sync_session = None;
                if !self.lan_sync_is_error {
                    self.lan_sync_status.clear();
                }
            }
            PlatformEvent::TtsNotice(msg) => {
                self.tts_notice = Some(msg);
            }
            PlatformEvent::UpdateCheckDone(res) => match res {
                Ok(info) => {
                    self.update.current_version = info.current_version;
                    self.update.latest_version = info.latest_version;
                    self.update.size_bytes = info.size_bytes;
                    self.update.release_notes = info.release_notes;
                    self.update.verified = info.verified;
                    if info.up_to_date {
                        self.update.phase = UpdatePhase::UpToDate;
                        self.update.message = format!(
                            "Bạn đang dùng bản mới nhất (v{}).",
                            self.update.current_version
                        );
                    } else {
                        self.update.phase = UpdatePhase::Available;
                        self.update.message.clear();
                    }
                }
                Err(err) => {
                    self.update.phase = UpdatePhase::Error;
                    self.update.message = err;
                }
            },
            PlatformEvent::UpdateProgress(p) => {
                self.update.downloaded = p.downloaded;
                self.update.total = p.total;
                self.update.percent = p.percent;
                self.update.message = p.message;
                self.update.phase = match p.stage.as_str() {
                    "verifying" => UpdatePhase::Verifying,
                    "testing" => UpdatePhase::Testing,
                    "installing" => UpdatePhase::Installing,
                    _ => UpdatePhase::Downloading,
                };
            }
            PlatformEvent::UpdateInstallError(err) => {
                self.update.phase = UpdatePhase::Error;
                self.update.message = err;
            }
        }
    }
}
