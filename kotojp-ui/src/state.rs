use crate::platform::{PlatformBridge, PlatformEvent};
use crate::theme::ThemeMode;
use kotojp_core::KotoJpCore;
use kotojp_core::models::{
    AssistantReply, ConfusablePair, ConjugationItem, DashboardStats, HandwritingCandidate,
    KanjiEntry, LessonSummary, PitchMora, QuizQuestion, ReviewRating, RubySegment, SchedulePreview,
    StrokePoint, VocabEntry,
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
pub enum DictSubMode {
    Vocab,
    Confusables,
    Assistant,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PracticeSubMode {
    Flashcard,
    Quiz,
    Typing,
    Writing,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CourseSubTab {
    Lessons,
    Kanji,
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
            current_version: "2.6.0".into(),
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
    pub pitch: Vec<PitchMora>,
    pub conjugations: Vec<ConjugationItem>,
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

    // Dictionary tab
    pub dict_mode: DictSubMode,
    pub search_query: String,
    pub lesson_filter: i32,
    pub lesson_picker_open: bool,
    pub status_filter: i32, // 0=All, 1=Fav, 2=Due, 3=Mastered
    pub vocab_results: Vec<VocabEntry>,
    pub selected_vocab: Option<VocabEntry>,
    pub detail_cache: Option<VocabDetailCache>,
    pub show_conjugation_table: bool,
    pub show_pitch_help: bool,

    pub pair_query: String,
    pub pairs: Vec<ConfusablePair>,

    pub assist_query: String,
    pub assist_reply: Option<AssistantReply>,

    // Practice tab
    pub practice_mode: PracticeSubMode,
    pub fc_lesson_filter: i32,
    pub fc_queue: Vec<VocabEntry>,
    pub fc_index: usize,
    pub fc_flipped: bool,
    pub fc_preview: Option<SchedulePreview>,
    pub fc_session_correct: usize,
    pub fc_session_total: usize,

    pub quiz_mode: String, // "meaning" | "reading" | "listening" | "fill_blank"
    pub quiz_questions: Vec<QuizQuestion>,
    pub quiz_index: usize,
    pub quiz_score: usize,
    pub quiz_chosen_idx: Option<usize>,

    pub typing_queue: Vec<VocabEntry>,
    pub typing_index: usize,
    pub typing_input: String,
    pub typing_kana_preview: String,
    pub typing_matched: bool,
    pub typing_show_hint: bool,

    pub writing_kanji_list: Vec<KanjiEntry>,
    pub writing_index: usize,
    pub writing_stroke_idx: usize,
    pub writing_strokes: Vec<Vec<StrokePoint>>,
    pub writing_last_score: Option<f32>,
    pub writing_anim_started: Option<Instant>,

    // Courses tab
    pub course_subtab: CourseSubTab,
    pub kanji_query: String,
    pub kanji_list: Vec<KanjiEntry>,
    pub selected_kanji: Option<KanjiEntry>,
    pub selected_kanji_vocabs: Vec<VocabEntry>,

    // Stats, Sync, Backup, Update
    pub leeches: Vec<VocabEntry>,
    pub sync_server_addr: Option<String>,
    pub peer_addr_input: String,
    pub sync_status: String,
    pub sync_busy: bool,
    pub backup_status: String,
    pub update: UpdateUiState,

    // Overlays
    pub spotlight_open: bool,
    pub spotlight_just_opened: bool,
    pub spotlight_query: String,
    pub spotlight_results: Vec<VocabEntry>,

    pub hw_open: bool,
    pub hw_strokes: Vec<Vec<StrokePoint>>,
    pub hw_candidates: Vec<HandwritingCandidate>,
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

        let saved_peer = core
            .get_setting("last_peer_addr".into())
            .ok()
            .flatten()
            .unwrap_or_default();

        let stats = core.get_dashboard_stats().unwrap_or(DashboardStats {
            total_vocab: 0,
            total_kanji: 0,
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
            .search_vocab(String::new(), -1, 0, 120)
            .unwrap_or_default();
        let selected_vocab = vocab_results.first().cloned();
        let pairs = core
            .list_confusable_pairs(String::new())
            .unwrap_or_default();
        let kanji_list = core.list_kanji(String::new(), -1, 400).unwrap_or_default();
        let leeches = core.get_leech_words(20).unwrap_or_default();

        let mut st = Self {
            core,
            active_tab: AppTab::Home,
            theme_mode,
            daily_goal,
            onboarding_done,
            show_romaji,
            stats,
            lessons,
            dict_mode: DictSubMode::Vocab,
            search_query: String::new(),
            lesson_filter: -1,
            lesson_picker_open: false,
            status_filter: 0,
            vocab_results,
            selected_vocab,
            detail_cache: None,
            show_conjugation_table: false,
            show_pitch_help: false,
            pair_query: String::new(),
            pairs,
            assist_query: String::new(),
            assist_reply: None,
            practice_mode: PracticeSubMode::Flashcard,
            fc_lesson_filter: -1,
            fc_queue: vec![],
            fc_index: 0,
            fc_flipped: false,
            fc_preview: None,
            fc_session_correct: 0,
            fc_session_total: 0,
            quiz_mode: "meaning".into(),
            quiz_questions: vec![],
            quiz_index: 0,
            quiz_score: 0,
            quiz_chosen_idx: None,
            typing_queue: vec![],
            typing_index: 0,
            typing_input: String::new(),
            typing_kana_preview: String::new(),
            typing_matched: false,
            typing_show_hint: false,
            writing_kanji_list: kanji_list.clone(),
            writing_index: 0,
            writing_stroke_idx: 0,
            writing_strokes: vec![],
            writing_last_score: None,
            writing_anim_started: None,
            course_subtab: CourseSubTab::Lessons,
            kanji_query: String::new(),
            kanji_list,
            selected_kanji: None,
            selected_kanji_vocabs: vec![],
            leeches,
            sync_server_addr: None,
            peer_addr_input: saved_peer,
            sync_status: String::new(),
            sync_busy: false,
            backup_status: String::new(),
            update: UpdateUiState {
                current_version: app_version,
                ..Default::default()
            },
            spotlight_open: false,
            spotlight_just_opened: false,
            spotlight_query: String::new(),
            spotlight_results: vec![],
            hw_open: false,
            hw_strokes: vec![],
            hw_candidates: vec![],
        };

        st.rebuild_detail_cache();
        st.start_flashcard_session(-1);
        st.start_quiz_session("meaning");
        st.start_typing_session();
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
        if let Ok(lw) = self.core.get_leech_words(20) {
            self.leeches = lw;
        }
    }

    pub fn reload_vocab_search(&mut self) {
        if let Ok(res) = self.core.search_vocab(
            self.search_query.clone(),
            self.lesson_filter,
            self.status_filter,
            150,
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

    pub fn select_vocab(&mut self, vocab: VocabEntry) {
        self.selected_vocab = Some(vocab);
        self.show_conjugation_table = false;
        self.rebuild_detail_cache();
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
        let pitch = kotojp_core::compute_pitch_accent(v.hiragana.clone(), v.pitch_accent.clone());
        let conjugations =
            kotojp_core::conjugate_word(v.kanji.clone(), v.hiragana.clone(), v.word_type.clone());
        self.detail_cache = Some(VocabDetailCache {
            vocab_id: v.id.clone(),
            rubies,
            pitch,
            conjugations,
        });
    }

    pub fn set_pair_query(&mut self, q: String) {
        self.pair_query = q;
        self.pairs = self
            .core
            .list_confusable_pairs(self.pair_query.clone())
            .unwrap_or_default();
    }

    pub fn run_assistant(&mut self, query: &str) {
        self.assist_query = query.to_string();
        if let Ok(rep) = self.core.ask_offline_assistant(self.assist_query.clone()) {
            self.assist_reply = Some(rep);
        }
    }

    pub fn start_flashcard_session(&mut self, lesson_filter: i32) {
        self.fc_lesson_filter = lesson_filter;
        self.fc_queue = self
            .core
            .get_due_cards(lesson_filter, 20, 40)
            .unwrap_or_default();
        self.fc_index = 0;
        self.fc_flipped = false;
        self.fc_session_correct = 0;
        self.fc_session_total = 0;
        self.refresh_fc_preview();
    }

    pub fn start_leech_flashcard_session(&mut self) {
        if self.leeches.is_empty() {
            self.start_flashcard_session(-1);
        } else {
            self.fc_lesson_filter = -1;
            self.fc_queue = self.leeches.clone();
            self.fc_index = 0;
            self.fc_flipped = false;
            self.fc_session_correct = 0;
            self.fc_session_total = 0;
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
        let _ = self.core.submit_review(card.id, rating, 2500);
        self.fc_session_total += 1;
        if rating != ReviewRating::Again {
            self.fc_session_correct += 1;
        }
        self.fc_index += 1;
        self.fc_flipped = false;
        self.refresh_fc_preview();
        self.refresh_stats();
    }

    pub fn refresh_fc_preview(&mut self) {
        self.fc_preview = self
            .fc_queue
            .get(self.fc_index)
            .and_then(|c| self.core.preview_card_schedule(c.id.clone()).ok());
    }

    pub fn start_quiz_session(&mut self, mode: &str) {
        self.quiz_mode = mode.to_string();
        self.quiz_questions = self
            .core
            .generate_quiz(-1, mode.to_string(), 10)
            .unwrap_or_default();
        self.quiz_index = 0;
        self.quiz_score = 0;
        self.quiz_chosen_idx = None;
    }

    pub fn answer_quiz(&mut self, idx: usize) {
        if self.quiz_chosen_idx.is_some() {
            return;
        }
        if let Some(q) = self.quiz_questions.get(self.quiz_index)
            && idx < q.options.len()
        {
            self.quiz_chosen_idx = Some(idx);
            if idx as i32 == q.correct_index {
                self.quiz_score += 1;
            }
        }
    }

    pub fn next_quiz_question(&mut self) {
        if self.quiz_index < self.quiz_questions.len() {
            self.quiz_index += 1;
            self.quiz_chosen_idx = None;
        }
    }

    pub fn start_typing_session(&mut self) {
        let mut items = self
            .core
            .search_vocab(String::new(), -1, 0, 30)
            .unwrap_or_default();
        items.shuffle(&mut thread_rng());
        self.typing_queue = items;
        self.typing_index = 0;
        self.typing_input.clear();
        self.typing_kana_preview.clear();
        self.typing_matched = false;
        self.typing_show_hint = false;
    }

    pub fn update_typing_input(&mut self, text: String, platform: &dyn PlatformBridge) {
        self.typing_input = text;
        let kana = kotojp_core::romaji_to_kana(self.typing_input.clone(), false);
        self.typing_kana_preview = kana.clone();
        if let Some(v) = self.typing_queue.get(self.typing_index) {
            let expected = v.hiragana.split('/').next().unwrap_or("").trim();
            if !expected.is_empty() && kana == expected && !self.typing_matched {
                self.typing_matched = true;
                platform.speak_japanese(expected, 1.0);
            }
        }
    }

    pub fn next_typing_word(&mut self) {
        if !self.typing_queue.is_empty() {
            self.typing_index = (self.typing_index + 1) % self.typing_queue.len();
        }
        self.typing_input.clear();
        self.typing_kana_preview.clear();
        self.typing_matched = false;
        self.typing_show_hint = false;
    }

    pub fn submit_writing_stroke(&mut self, stroke: Vec<StrokePoint>) {
        if stroke.len() < 2 {
            return;
        }
        self.writing_strokes.push(stroke);
        if let Some(k) = self.writing_kanji_list.get(self.writing_index) {
            if let Some(ref_svg) = k.strokes_svg.get(self.writing_stroke_idx)
                && let Some(last_s) = self.writing_strokes.last()
            {
                let sc = kotojp_core::score_kanji_stroke(last_s.clone(), ref_svg.clone(), 109.0);
                self.writing_last_score = Some(sc);
            }
            if self.writing_stroke_idx + 1 < k.strokes_svg.len() {
                self.writing_stroke_idx += 1;
            }
        }
    }

    pub fn clear_writing(&mut self) {
        self.writing_strokes.clear();
        self.writing_stroke_idx = 0;
        self.writing_last_score = None;
    }

    pub fn next_writing_stroke(&mut self) {
        let total = self
            .writing_kanji_list
            .get(self.writing_index)
            .map(|k| k.strokes_svg.len().max(1))
            .unwrap_or(1);
        self.writing_stroke_idx = (self.writing_stroke_idx + 1) % total;
    }

    pub fn next_writing_kanji(&mut self) {
        if !self.writing_kanji_list.is_empty() {
            self.writing_index = (self.writing_index + 1) % self.writing_kanji_list.len();
        }
        self.writing_stroke_idx = 0;
        self.writing_strokes.clear();
        self.writing_last_score = None;
        self.writing_anim_started = None;
    }

    pub fn writing_anim_progress(&mut self) -> Option<f32> {
        let t0 = self.writing_anim_started?;
        let elapsed = t0.elapsed().as_secs_f32();
        if elapsed >= 0.85 {
            self.writing_anim_started = None;
            None
        } else {
            Some((elapsed / 0.85).clamp(0.0, 1.0))
        }
    }

    pub fn jump_to_kanji_writing(&mut self, kanji_char: &str) {
        if let Some(pos) = self
            .writing_kanji_list
            .iter()
            .position(|k| k.kanji == kanji_char)
        {
            self.writing_index = pos;
        } else if let Ok(Some(entry)) = self.core.get_kanji(kanji_char.to_string()) {
            self.writing_kanji_list.insert(0, entry);
            self.writing_index = 0;
        }
        self.writing_stroke_idx = 0;
        self.writing_strokes.clear();
        self.writing_last_score = None;
        self.writing_anim_started = None;
        self.practice_mode = PracticeSubMode::Writing;
        self.active_tab = AppTab::Practice;
    }

    pub fn filter_kanji(&mut self, q: String) {
        self.kanji_query = q;
        if let Ok(list) = self.core.list_kanji(self.kanji_query.clone(), -1, 400) {
            self.kanji_list = list;
        }
    }

    pub fn open_kanji_detail(&mut self, entry: KanjiEntry) {
        let vocabs = self
            .core
            .get_vocab_by_kanji(entry.kanji.clone(), 12)
            .unwrap_or_default();
        self.selected_kanji = Some(entry);
        self.selected_kanji_vocabs = vocabs;
    }

    pub fn open_spotlight(&mut self) {
        self.spotlight_open = true;
        self.spotlight_just_opened = true;
        self.spotlight_query.clear();
        self.spotlight_results = self
            .core
            .search_vocab(String::new(), -1, 0, 10)
            .unwrap_or_default();
    }

    pub fn update_spotlight_query(&mut self, q: String) {
        self.spotlight_query = q;
        self.spotlight_results = self
            .core
            .search_vocab(self.spotlight_query.clone(), -1, 0, 12)
            .unwrap_or_default();
    }

    pub fn select_spotlight_vocab(&mut self, vocab: VocabEntry) {
        self.spotlight_open = false;
        self.select_vocab(vocab);
        self.dict_mode = DictSubMode::Vocab;
        self.active_tab = AppTab::Dictionary;
    }

    pub fn add_hw_stroke(&mut self, stroke: Vec<StrokePoint>) {
        if stroke.len() < 2 {
            return;
        }
        self.hw_strokes.push(stroke);
        self.hw_candidates = self
            .core
            .recognize_handwriting(self.hw_strokes.clone(), 6)
            .unwrap_or_default();
    }

    pub fn undo_hw_stroke(&mut self) {
        self.hw_strokes.pop();
        self.hw_candidates = if self.hw_strokes.is_empty() {
            vec![]
        } else {
            self.core
                .recognize_handwriting(self.hw_strokes.clone(), 6)
                .unwrap_or_default()
        };
    }

    pub fn clear_hw(&mut self) {
        self.hw_strokes.clear();
        self.hw_candidates.clear();
    }

    pub fn pick_hw_candidate(&mut self, kanji: String) {
        self.search_query = kanji;
        self.lesson_filter = -1;
        self.status_filter = 0;
        self.dict_mode = DictSubMode::Vocab;
        self.reload_vocab_search();
        self.hw_open = false;
        self.active_tab = AppTab::Dictionary;
    }

    pub fn start_lan_server(&mut self) {
        match self.core.start_lan_sync_server(47890) {
            Ok(addr) => {
                self.sync_server_addr = Some(addr.clone());
                self.sync_status = format!("Đang mở cổng nhận đồng bộ tại {}", addr);
            }
            Err(e) => self.sync_status = format!("Không mở được cổng: {}", e),
        }
    }

    pub fn stop_lan_server(&mut self) {
        let _ = self.core.stop_lan_sync_server();
        self.sync_server_addr = None;
        self.sync_status = "Đã tắt kết nối Wi-Fi.".into();
    }

    pub fn export_backup_via(&mut self, platform: &dyn PlatformBridge) {
        match self.core.export_backup_json() {
            Ok(json) => match platform.export_backup_dialog("kotojp_backup.kotojp", &json) {
                Ok(Some(path)) => self.backup_status = format!("Đã lưu bản sao lưu tại: {}", path),
                Ok(None) => {}
                Err(e) => self.backup_status = format!("Lỗi lưu file: {}", e),
            },
            Err(e) => self.backup_status = format!("Lỗi xuất dữ liệu: {}", e),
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
                        self.backup_status = msg;
                        self.refresh_stats();
                    }
                    Err(e) => self.backup_status = format!("Lỗi khôi phục: {}", e),
                }
            }
            Ok(None) => {}
            Err(e) => self.backup_status = format!("Lỗi mở file: {}", e),
        }
    }

    pub fn apply_platform_event(&mut self, ev: PlatformEvent) {
        match ev {
            PlatformEvent::OpenSpotlight => self.open_spotlight(),
            PlatformEvent::ActivateWindow | PlatformEvent::QuitApp => {}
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
            PlatformEvent::LanSyncDone(res) => {
                self.sync_busy = false;
                match res {
                    Ok(r) => {
                        self.sync_status = format!(
                            "Đồng bộ thành công: cập nhật {} thẻ, thêm {} lượt ôn!",
                            r.cards_updated, r.logs_added
                        );
                        self.refresh_stats();
                    }
                    Err(e) => {
                        self.sync_status = format!("Lỗi đồng bộ: {}", e);
                    }
                }
            }
            PlatformEvent::LanServerStarted(res) => match res {
                Ok(addr) => self.sync_server_addr = Some(addr),
                Err(e) => self.sync_status = e,
            },
        }
    }
}
