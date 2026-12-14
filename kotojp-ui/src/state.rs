use crate::theme::ThemeMode;
use kotojp_core::models::{
    AssistantReply, ConfusablePair, ConjugationItem, DashboardStats, HandwritingCandidate,
    KanjiEntry, LessonSummary, PitchMora, QuizQuestion, RubySegment, SchedulePreview, StrokePoint,
    VocabEntry,
};
use kotojp_core::KotoJpCore;
use rand::seq::SliceRandom;
use rand::thread_rng;
use std::sync::Arc;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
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
            current_version: "2.5.0".into(),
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
    pub status_filter: i32, // 0=All, 1=Fav, 2=Due, 3=Mastered
    pub vocab_results: Vec<VocabEntry>,
    pub selected_vocab: Option<VocabEntry>,
    pub detail_cache: Option<VocabDetailCache>,
    pub show_conjugation_table: bool,
    pub show_pitch_help: bool,
    pub mobile_show_detail: bool,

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
    pub fc_flip_started_at: Option<f64>,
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
    pub writing_anim_started_at: Option<f64>,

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
            status_filter: 0,
            vocab_results,
            selected_vocab,
            detail_cache: None,
            show_conjugation_table: false,
            show_pitch_help: false,
            mobile_show_detail: false,
            pair_query: String::new(),
            pairs,
            assist_query: String::new(),
            assist_reply: None,
            practice_mode: PracticeSubMode::Flashcard,
            fc_lesson_filter: -1,
            fc_queue: vec![],
            fc_index: 0,
            fc_flipped: false,
            fc_flip_started_at: None,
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
            writing_anim_started_at: None,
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
                } else if self.search_query.is_empty() {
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
        self.mobile_show_detail = true;
        self.show_conjugation_table = false;
        self.rebuild_detail_cache();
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

    pub fn start_flashcard_session(&mut self, lesson_filter: i32) {
        self.fc_lesson_filter = lesson_filter;
        self.fc_queue = self
            .core
            .get_due_cards(lesson_filter, 20, 40)
            .unwrap_or_default();
        self.fc_index = 0;
        self.fc_flipped = false;
        self.fc_flip_started_at = None;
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
            self.fc_flip_started_at = None;
            self.fc_session_correct = 0;
            self.fc_session_total = 0;
            self.refresh_fc_preview();
        }
        self.practice_mode = PracticeSubMode::Flashcard;
        self.active_tab = AppTab::Practice;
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
        self.writing_anim_started_at = None;
        self.practice_mode = PracticeSubMode::Writing;
        self.active_tab = AppTab::Practice;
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
}
