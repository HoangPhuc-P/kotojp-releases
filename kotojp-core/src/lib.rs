pub mod db;
pub mod error;
pub mod fsrs;
pub mod japanese;
pub mod models;

use crate::db::Database;
use crate::error::KotoJpError;
use crate::models::{
    BackupImportResult, DashboardStats, LessonSummary, QuizQuestion, ReviewRating, RubySegment,
    SchedulePreview, SrsCardRecord, VocabEntry,
};
use std::sync::{Arc, Mutex};

uniffi::setup_scaffolding!();

/// Single canonical dataset version shared by Windows Desktop and Android.
pub const VOCAB_DATASET_VERSION: &str = "2026-12-25-v3.1.0";

#[uniffi::export]
pub fn vocab_dataset_version() -> String {
    VOCAB_DATASET_VERSION.to_string()
}

#[uniffi::export]
pub fn parse_furigana(surface: String, reading: String) -> Vec<RubySegment> {
    japanese::parse_furigana(&surface, &reading)
}

#[derive(uniffi::Object)]
pub struct KotoJpCore {
    db: Arc<Mutex<Database>>,
}

#[uniffi::export]
impl KotoJpCore {
    #[uniffi::constructor]
    pub fn open(db_path: String) -> Result<Self, KotoJpError> {
        let db = Database::open(&db_path)?;
        Ok(Self {
            db: Arc::new(Mutex::new(db)),
        })
    }

    pub fn import_vocab_json(&self, json_str: String) -> Result<i32, KotoJpError> {
        self.db_lock()?.import_vocab_json(&json_str)
    }

    pub fn import_legacy_progress_json(&self, json_str: String) -> Result<i32, KotoJpError> {
        self.db_lock()?.import_legacy_progress_json(&json_str)
    }

    pub fn vocab_count(&self) -> Result<i32, KotoJpError> {
        self.db_lock()?.vocab_count()
    }

    pub fn search_vocab(
        &self,
        query: String,
        lesson_filter: i32,
        status_filter: i32,
        limit: i32,
    ) -> Result<Vec<VocabEntry>, KotoJpError> {
        self.db_lock()?
            .search_vocab(&query, lesson_filter, status_filter, limit)
    }

    pub fn toggle_favorite(&self, vocab_id: String) -> Result<bool, KotoJpError> {
        self.db_lock()?.toggle_favorite(&vocab_id)
    }

    pub fn toggle_mastered(&self, vocab_id: String) -> Result<bool, KotoJpError> {
        self.db_lock()?.toggle_mastered(&vocab_id)
    }

    pub fn preview_card_schedule(&self, vocab_id: String) -> Result<SchedulePreview, KotoJpError> {
        self.db_lock()?.preview_card_schedule(&vocab_id, None)
    }

    pub fn submit_review(
        &self,
        vocab_id: String,
        rating: ReviewRating,
        duration_ms: i64,
    ) -> Result<SrsCardRecord, KotoJpError> {
        self.db_lock()?
            .submit_review(&vocab_id, rating, duration_ms, None)
    }

    pub fn submit_quiz_answer(
        &self,
        vocab_id: String,
        is_correct: bool,
        duration_ms: i64,
    ) -> Result<SrsCardRecord, KotoJpError> {
        self.db_lock()?
            .submit_quiz_answer(&vocab_id, is_correct, duration_ms, None)
    }

    pub fn can_undo_review(&self) -> bool {
        self.db_lock()
            .map(|db| db.can_undo_review())
            .unwrap_or(false)
    }

    pub fn clear_review_undo(&self) -> Result<(), KotoJpError> {
        self.db_lock()?.clear_review_undo();
        Ok(())
    }

    pub fn undo_last_review(&self) -> Result<Option<String>, KotoJpError> {
        self.db_lock()?.undo_last_review()
    }

    pub fn get_due_cards(
        &self,
        lesson_filter: i32,
        new_limit: i32,
        total_limit: i32,
    ) -> Result<Vec<VocabEntry>, KotoJpError> {
        self.db_lock()?
            .get_due_cards(lesson_filter, new_limit, total_limit, None)
    }

    pub fn get_lesson_practice_cards(
        &self,
        lesson: i32,
        limit: i32,
    ) -> Result<Vec<VocabEntry>, KotoJpError> {
        self.db_lock()?
            .get_lesson_practice_cards(lesson, limit, None)
    }

    pub fn get_lesson_summaries(&self) -> Result<Vec<LessonSummary>, KotoJpError> {
        self.db_lock()?.get_lesson_summaries(None)
    }

    pub fn get_leech_words(&self, limit: i32) -> Result<Vec<VocabEntry>, KotoJpError> {
        self.db_lock()?.get_leech_words(limit)
    }

    pub fn get_dashboard_stats(&self) -> Result<DashboardStats, KotoJpError> {
        self.db_lock()?.get_dashboard_stats(None)
    }

    pub fn generate_quiz(
        &self,
        lesson_filter: i32,
        mode: String,
        count: i32,
    ) -> Result<Vec<QuizQuestion>, KotoJpError> {
        self.db_lock()?.generate_quiz(lesson_filter, &mode, count)
    }

    pub fn get_setting(&self, key: String) -> Result<Option<String>, KotoJpError> {
        self.db_lock()?.get_setting(&key)
    }

    pub fn set_setting(&self, key: String, value: String) -> Result<(), KotoJpError> {
        self.db_lock()?.set_setting(&key, &value)
    }

    pub fn export_backup_json(&self) -> Result<String, KotoJpError> {
        self.db_lock()?.export_backup_json()
    }

    pub fn import_backup_json(&self, json_str: String) -> Result<BackupImportResult, KotoJpError> {
        self.db_lock()?.import_backup_json(&json_str)
    }
}

impl KotoJpCore {
    fn db_lock(&self) -> Result<std::sync::MutexGuard<'_, Database>, KotoJpError> {
        self.db.lock().map_err(|_| KotoJpError::Database {
            msg: "Không thể truy cập dữ liệu học tập lúc này.".into(),
        })
    }
}
