use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, uniffi::Enum)]
pub enum ReviewRating {
    Again = 1,
    Hard = 2,
    Good = 3,
    Easy = 4,
}

impl ReviewRating {
    pub fn from_i32(v: i32) -> Option<Self> {
        match v {
            1 => Some(Self::Again),
            2 => Some(Self::Hard),
            3 => Some(Self::Good),
            4 => Some(Self::Easy),
            _ => None,
        }
    }

    pub fn as_i32(self) -> i32 {
        self as i32
    }

    pub fn grade_f64(self) -> f64 {
        self as i32 as f64
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, uniffi::Enum)]
pub enum CardState {
    New = 0,
    Learning = 1,
    Review = 2,
    Relearning = 3,
}

impl CardState {
    pub fn from_i32(v: i32) -> Self {
        match v {
            1 => Self::Learning,
            2 => Self::Review,
            3 => Self::Relearning,
            _ => Self::New,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, uniffi::Record)]
pub struct RubySegment {
    pub base: String,
    pub ruby: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, uniffi::Record)]
pub struct PitchMora {
    pub mora: String,
    pub high: bool,
    pub drop_after: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize, uniffi::Record)]
pub struct ConjugationItem {
    pub name: String,
    pub label_jp: String,
    pub form: String,
    pub reading: String,
    pub note: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, uniffi::Record)]
pub struct VocabEntry {
    pub id: String,
    pub lesson: i32,
    pub lesson_title: String,
    pub kanji: String,
    pub hiragana: String,
    pub romaji: String,
    pub hanviet: String,
    pub meaning: String,
    pub word_type: String,
    pub level: String,
    pub example_jp: String,
    pub example_romaji: String,
    pub example_vi: String,
    pub note: String,
    pub pitch_accent: String,
    pub is_favorite: bool,
    pub is_mastered: bool,
    pub srs_state: CardState,
    pub due_at: i64,
    pub reps: i32,
    pub lapses: i32,
    pub stability: f64,
    pub difficulty: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize, uniffi::Record)]
pub struct KanjiEntry {
    pub kanji: String,
    pub soumatome_index: Option<i32>,
    pub soumatome_page: Option<i32>,
    pub hanviet: String,
    pub onyomi: String,
    pub kunyomi: String,
    pub meaning_vi: String,
    pub stroke_count: i32,
    pub radical: String,
    pub strokes_svg: Vec<String>,
    pub level: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, uniffi::Record)]
pub struct ConfusablePair {
    pub id: String,
    pub title: String,
    pub category: String,
    pub word_a_kanji: String,
    pub word_a_reading: String,
    pub word_a_hanviet: String,
    pub word_a_summary: String,
    pub word_a_example: String,
    pub word_a_vocab_id: Option<String>,
    pub word_b_kanji: String,
    pub word_b_reading: String,
    pub word_b_hanviet: String,
    pub word_b_summary: String,
    pub word_b_example: String,
    pub word_b_vocab_id: Option<String>,
    pub tip: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, uniffi::Record)]
pub struct SchedulePreview {
    pub again_label: String,
    pub hard_label: String,
    pub good_label: String,
    pub easy_label: String,
    pub again_days: i32,
    pub hard_days: i32,
    pub good_days: i32,
    pub easy_days: i32,
}

#[derive(Debug, Clone, Serialize, Deserialize, uniffi::Record)]
pub struct SrsCardRecord {
    pub vocab_id: String,
    pub state: i32,
    pub stability: f64,
    pub difficulty: f64,
    pub elapsed_days: i32,
    pub scheduled_days: i32,
    pub reps: i32,
    pub lapses: i32,
    pub due_at: i64,
    pub last_review: i64,
    pub is_favorite: bool,
    pub is_mastered: bool,
    pub updated_at: i64,
}

#[derive(Debug, Clone, Serialize, Deserialize, uniffi::Record)]
pub struct ReviewLogRecord {
    pub id: String,
    pub vocab_id: String,
    pub rating: i32,
    pub state_before: i32,
    pub elapsed_days: i32,
    pub scheduled_days: i32,
    pub reviewed_at: i64,
    pub duration_ms: i64,
}

#[derive(Debug, Clone, Serialize, Deserialize, uniffi::Record)]
pub struct SettingRecord {
    pub key: String,
    pub value: String,
    pub updated_at: i64,
}

#[derive(Debug, Clone, Serialize, Deserialize, uniffi::Record)]
pub struct DailyStat {
    pub date: String,
    pub count: i32,
}

#[derive(Debug, Clone, Serialize, Deserialize, uniffi::Record)]
pub struct LessonSummary {
    pub lesson: i32,
    pub title: String,
    pub total: i32,
    pub mastered: i32,
    pub due: i32,
    pub favorites: i32,
}

#[derive(Debug, Clone, Serialize, Deserialize, uniffi::Record)]
pub struct DashboardStats {
    pub total_vocab: i32,
    pub total_kanji: i32,
    pub total_lessons: i32,
    pub due_count: i32,
    pub new_count: i32,
    pub mastered_count: i32,
    pub favorite_count: i32,
    pub leech_count: i32,
    pub reviewed_today: i32,
    pub streak_days: i32,
    pub retention_rate: f64,
    pub heatmap_30d: Vec<DailyStat>,
}

#[derive(Debug, Clone, Serialize, Deserialize, uniffi::Record)]
pub struct QuizQuestion {
    pub vocab_id: String,
    pub mode: String,
    pub prompt: String,
    pub sub_prompt: String,
    pub correct_answer: String,
    pub options: Vec<String>,
    pub correct_index: i32,
    pub hint: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, uniffi::Record)]
pub struct StrokePoint {
    pub x: f32,
    pub y: f32,
}

#[derive(Debug, Clone, Serialize, Deserialize, uniffi::Record)]
pub struct HandwritingCandidate {
    pub kanji: String,
    pub hanviet: String,
    pub meaning_vi: String,
    pub stroke_count: i32,
    pub score: f32,
}

#[derive(Debug, Clone, Serialize, Deserialize, uniffi::Record)]
pub struct AssistantReply {
    pub answer: String,
    pub matched_vocab_ids: Vec<String>,
    pub matched_pair_ids: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, uniffi::Record)]
pub struct SyncPayload {
    pub device_id: String,
    pub exported_at: i64,
    pub cards: Vec<SrsCardRecord>,
    pub review_logs: Vec<ReviewLogRecord>,
    pub settings: Vec<SettingRecord>,
}

#[derive(Debug, Clone, Serialize, Deserialize, uniffi::Record)]
pub struct SyncResult {
    pub peer_device_id: String,
    pub cards_merged: i32,
    pub cards_updated: i32,
    pub logs_added: i32,
    pub settings_updated: i32,
}
