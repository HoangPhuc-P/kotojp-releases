use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, uniffi::Enum)]
pub enum ReviewRating {
    Again = 1,
    Hard = 2,
    Good = 3,
    Easy = 4,
}

impl ReviewRating {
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

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, uniffi::Record)]
pub struct RubySegment {
    pub base: String,
    pub ruby: Option<String>,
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
    #[serde(default)]
    pub favorite_updated_at: i64,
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
pub struct BackupImportResult {
    pub cards_merged: i32,
    pub cards_updated: i32,
    pub logs_added: i32,
    pub settings_updated: i32,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, uniffi::Record)]
pub struct DictEntry {
    pub id: String,
    pub kanji: String,
    pub hiragana: String,
    pub romaji: String,
    pub hanviet: String,
    pub meaning_vi: String,
    pub meaning_en: String,
    pub word_type: String,
    pub pos_tags: String,
    pub level: String,
    pub pitch_accent: i32,
    pub gairaigo_origin: String,
    pub example_jp: String,
    pub example_vi: String,
    pub vocab_id: Option<String>,
    pub is_in_srs: bool,
    pub freq_rank: i32,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, uniffi::Record)]
pub struct DeinflectionMatch {
    pub surface: String,
    pub base_form: String,
    pub reason: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, uniffi::Record)]
pub struct QuickLookupResult {
    pub query: String,
    pub deinflections: Vec<DeinflectionMatch>,
    pub entries: Vec<DictEntry>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, uniffi::Record)]
pub struct KanjiInfo {
    pub character: String,
    pub hanviet: String,
    pub on_readings: String,
    pub kun_readings: String,
    pub meaning_vi: String,
    pub meaning_en: String,
    pub radical: String,
    pub stroke_count: i32,
    pub jlpt: String,
    pub grade: i32,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, uniffi::Record)]
pub struct ConjugationRow {
    pub form_name: String,
    pub japanese: String,
    pub reading: String,
    pub romaji: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, uniffi::Record)]
pub struct MaturityStats {
    pub new_count: i32,
    pub learning_count: i32,
    pub young_count: i32,
    pub mature_count: i32,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, uniffi::Record)]
pub struct CustomVocabRecord {
    pub id: String,
    pub kanji: String,
    pub hiragana: String,
    pub romaji: String,
    pub hanviet: String,
    pub meaning: String,
    pub word_type: String,
    pub level: String,
    pub example_jp: String,
    pub example_vi: String,
    pub note: String,
    pub updated_at: i64,
    pub deleted: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, uniffi::Record)]
pub struct UserNoteRecord {
    pub vocab_id: String,
    pub note: String,
    pub updated_at: i64,
}
