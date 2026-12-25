use crate::platform::{PlatformBridge, PlatformEvent};
use crate::theme::ThemeMode;
use kotojp_core::KotoJpCore;
use kotojp_core::models::{
    DashboardStats, LessonSummary, QuizQuestion, ReviewRating, RubySegment, SchedulePreview,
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

    pub stats: DashboardStats,
    pub lessons: Vec<LessonSummary>,

    // Dictionary tab (all 807 words supported)
    pub search_query: String,
    pub lesson_filter: i32,
    pub lesson_picker_open: bool,
    pub status_filter: i32, // 0=All, 1=Fav, 2=Due, 3=Mastered
    pub vocab_results: Vec<VocabEntry>,
    pub selected_vocab: Option<VocabEntry>,
    pub detail_cache: Option<VocabDetailCache>,

    // Practice tab
    pub practice_mode: PracticeSubMode,
    pub fc_lesson_filter: i32,
    pub fc_lesson_picker_open: bool,
    pub fc_queue: Vec<VocabEntry>,
    pub fc_index: usize,
    pub fc_flipped: bool,
    pub fc_card_shown_at: Instant,
    pub fc_preview: Option<SchedulePreview>,
    pub fc_session_correct: usize,
    pub fc_session_total: usize,
    pub fc_rating_history: Vec<bool>,
    pub can_undo_fc: bool,

    pub quiz_mode: String, // "meaning" | "reading" | "listening" | "fill_blank"
    pub quiz_lesson_filter: i32,
    pub quiz_lesson_picker_open: bool,
    pub quiz_questions: Vec<QuizQuestion>,
    pub quiz_index: usize,
    pub quiz_score: usize,
    pub quiz_chosen_idx: Option<usize>,
    pub quiz_question_shown_at: Instant,

    // Stats, Backup & Update
    pub leeches: Vec<VocabEntry>,
    pub tts_notice: Option<String>,
    pub backup_status: String,
    pub backup_is_error: bool,
    pub update: UpdateUiState,

    // Spotlight overlay
    pub spotlight_open: bool,
    pub spotlight_just_opened: bool,
    pub spotlight_query: String,
    pub spotlight_results: Vec<VocabEntry>,
    pub spotlight_selected_idx: usize,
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
        let vocab_results = core
            .search_vocab(String::new(), -1, 0, 1000)
            .unwrap_or_default();
        let selected_vocab = vocab_results.first().cloned();
        let leeches = core.get_leech_words(30).unwrap_or_default();

        let mut st = Self {
            core,
            active_tab: AppTab::Home,
            theme_mode,
            daily_goal,
            onboarding_done,
            show_romaji,
            stats,
            lessons,
            search_query: String::new(),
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
            can_undo_fc: false,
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
            update: UpdateUiState {
                current_version: app_version,
                ..Default::default()
            },
            spotlight_open: false,
            spotlight_just_opened: false,
            spotlight_query: String::new(),
            spotlight_results: vec![],
            spotlight_selected_idx: 0,
        };

        st.rebuild_detail_cache();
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
        self.lesson_filter = -1;
        self.status_filter = 0;
        self.lesson_picker_open = false;
        self.reload_vocab_search();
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
            .get_due_cards(lesson_filter, 20, 40)
            .unwrap_or_default();
        self.fc_index = 0;
        self.fc_flipped = false;
        self.fc_card_shown_at = Instant::now();
        self.fc_session_correct = 0;
        self.fc_session_total = 0;
        self.fc_rating_history.clear();
        self.can_undo_fc = false;
        self.refresh_fc_preview();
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
        self.spotlight_open = true;
        self.spotlight_just_opened = true;
        self.spotlight_selected_idx = 0;
        self.spotlight_query.clear();
        self.spotlight_results = self
            .core
            .search_vocab(String::new(), -1, 0, 12)
            .unwrap_or_default();
    }

    pub fn update_spotlight_query(&mut self, q: String) {
        self.spotlight_query = q;
        self.spotlight_selected_idx = 0;
        self.spotlight_results = self
            .core
            .search_vocab(self.spotlight_query.clone(), -1, 0, 12)
            .unwrap_or_default();
    }

    pub fn move_spotlight_selection(&mut self, delta: isize) {
        let len = self.spotlight_results.len();
        if len == 0 {
            self.spotlight_selected_idx = 0;
            return;
        }
        let next = (self.spotlight_selected_idx as isize + delta).rem_euclid(len as isize);
        self.spotlight_selected_idx = next as usize;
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
