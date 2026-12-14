pub mod confusables;
pub mod db;
pub mod error;
pub mod fsrs;
pub mod japanese;
pub mod kanji;
pub mod models;
pub mod sync;

use crate::db::Database;
use crate::error::NihonGoError;
use crate::models::{
    AssistantReply, ConfusablePair, ConjugationItem, DashboardStats, HandwritingCandidate,
    KanjiEntry, LessonSummary, PitchMora, QuizQuestion, ReviewRating, RubySegment, SchedulePreview,
    SrsCardRecord, StrokePoint, SyncResult, VocabEntry,
};
use crate::sync::LanSyncServer;
use std::sync::{Arc, Mutex};

uniffi::setup_scaffolding!();

#[uniffi::export]
pub fn romaji_to_kana(input: String, katakana: bool) -> String {
    japanese::romaji_to_kana(&input, katakana)
}

#[uniffi::export]
pub fn parse_furigana(surface: String, reading: String) -> Vec<RubySegment> {
    japanese::parse_furigana(&surface, &reading)
}

#[uniffi::export]
pub fn compute_pitch_accent(reading: String, pitch_str: String) -> Vec<PitchMora> {
    japanese::compute_pitch_accent(&reading, &pitch_str)
}

#[uniffi::export]
pub fn conjugate_word(kanji: String, hiragana: String, word_type: String) -> Vec<ConjugationItem> {
    japanese::conjugate_word(&kanji, &hiragana, &word_type)
}

#[uniffi::export]
pub fn score_kanji_stroke(
    user_stroke: Vec<StrokePoint>,
    ref_svg_d: String,
    canvas_size: f32,
) -> f32 {
    kanji::score_single_stroke(&user_stroke, &ref_svg_d, canvas_size)
}

#[derive(uniffi::Object)]
pub struct NihonGoCore {
    db: Arc<Mutex<Database>>,
    sync_server: Mutex<Option<LanSyncServer>>,
    apk_provider: Arc<Mutex<Option<sync::ApkProviderConfig>>>,
}

#[uniffi::export]
impl NihonGoCore {
    #[uniffi::constructor]
    pub fn open(db_path: String) -> Result<Self, NihonGoError> {
        let db = Database::open(&db_path)?;
        Ok(Self {
            db: Arc::new(Mutex::new(db)),
            sync_server: Mutex::new(None),
            apk_provider: Arc::new(Mutex::new(None)),
        })
    }

    pub fn import_vocab_json(&self, json_str: String) -> Result<i32, NihonGoError> {
        self.db_lock()?.import_vocab_json(&json_str)
    }

    pub fn import_kanji_json(&self, json_str: String) -> Result<i32, NihonGoError> {
        self.db_lock()?.import_kanji_json(&json_str)
    }

    pub fn import_legacy_progress_json(&self, json_str: String) -> Result<i32, NihonGoError> {
        self.db_lock()?.import_legacy_progress_json(&json_str)
    }

    pub fn vocab_count(&self) -> Result<i32, NihonGoError> {
        self.db_lock()?.vocab_count()
    }

    pub fn kanji_count(&self) -> Result<i32, NihonGoError> {
        self.db_lock()?.kanji_count()
    }

    pub fn search_vocab(
        &self,
        query: String,
        lesson_filter: i32,
        status_filter: i32,
        limit: i32,
    ) -> Result<Vec<VocabEntry>, NihonGoError> {
        self.db_lock()?
            .search_vocab(&query, lesson_filter, status_filter, limit)
    }

    pub fn get_vocab_by_id(&self, vocab_id: String) -> Result<Option<VocabEntry>, NihonGoError> {
        self.db_lock()?.get_vocab_by_id(&vocab_id)
    }

    pub fn get_vocab_by_kanji(
        &self,
        kanji_char: String,
        limit: i32,
    ) -> Result<Vec<VocabEntry>, NihonGoError> {
        self.db_lock()?.get_vocab_by_kanji(&kanji_char, limit)
    }

    pub fn toggle_favorite(&self, vocab_id: String) -> Result<bool, NihonGoError> {
        self.db_lock()?.toggle_favorite(&vocab_id)
    }

    pub fn toggle_mastered(&self, vocab_id: String) -> Result<bool, NihonGoError> {
        self.db_lock()?.toggle_mastered(&vocab_id)
    }

    pub fn preview_card_schedule(&self, vocab_id: String) -> Result<SchedulePreview, NihonGoError> {
        self.db_lock()?.preview_card_schedule(&vocab_id, None)
    }

    pub fn submit_review(
        &self,
        vocab_id: String,
        rating: ReviewRating,
        duration_ms: i64,
    ) -> Result<SrsCardRecord, NihonGoError> {
        self.db_lock()?
            .submit_review(&vocab_id, rating, duration_ms, None)
    }

    pub fn get_due_cards(
        &self,
        lesson_filter: i32,
        new_limit: i32,
        total_limit: i32,
    ) -> Result<Vec<VocabEntry>, NihonGoError> {
        self.db_lock()?
            .get_due_cards(lesson_filter, new_limit, total_limit, None)
    }

    pub fn get_lesson_summaries(&self) -> Result<Vec<LessonSummary>, NihonGoError> {
        self.db_lock()?.get_lesson_summaries(None)
    }

    pub fn get_leech_words(&self, limit: i32) -> Result<Vec<VocabEntry>, NihonGoError> {
        self.db_lock()?.get_leech_words(limit)
    }

    pub fn get_dashboard_stats(&self) -> Result<DashboardStats, NihonGoError> {
        self.db_lock()?.get_dashboard_stats(None)
    }

    pub fn list_kanji(
        &self,
        query: String,
        page_filter: i32,
        limit: i32,
    ) -> Result<Vec<KanjiEntry>, NihonGoError> {
        self.db_lock()?.list_kanji(&query, page_filter, limit)
    }

    pub fn get_kanji(&self, ch: String) -> Result<Option<KanjiEntry>, NihonGoError> {
        self.db_lock()?.get_kanji(&ch)
    }

    pub fn recognize_handwriting(
        &self,
        strokes: Vec<Vec<StrokePoint>>,
        limit: i32,
    ) -> Result<Vec<HandwritingCandidate>, NihonGoError> {
        self.db_lock()?.recognize_handwriting(&strokes, limit)
    }

    pub fn list_confusable_pairs(
        &self,
        query: String,
    ) -> Result<Vec<ConfusablePair>, NihonGoError> {
        self.db_lock()?.list_confusable_pairs(&query)
    }

    pub fn ask_offline_assistant(&self, query: String) -> Result<AssistantReply, NihonGoError> {
        let guard = self.db_lock()?;
        let pairs = guard.list_confusable_pairs("")?;
        let vocabs = guard.search_vocab("", -1, 0, 1000)?;
        Ok(confusables::answer_offline_query(&query, &pairs, &vocabs))
    }

    pub fn generate_quiz(
        &self,
        lesson_filter: i32,
        mode: String,
        count: i32,
    ) -> Result<Vec<QuizQuestion>, NihonGoError> {
        self.db_lock()?.generate_quiz(lesson_filter, &mode, count)
    }

    pub fn get_setting(&self, key: String) -> Result<Option<String>, NihonGoError> {
        self.db_lock()?.get_setting(&key)
    }

    pub fn set_setting(&self, key: String, value: String) -> Result<(), NihonGoError> {
        self.db_lock()?.set_setting(&key, &value)
    }

    pub fn export_backup_json(&self) -> Result<String, NihonGoError> {
        let payload = self.db_lock()?.export_sync_payload()?;
        Ok(serde_json::to_string_pretty(&payload)?)
    }

    pub fn import_backup_json(&self, json_str: String) -> Result<SyncResult, NihonGoError> {
        let clean = json_str.trim_start_matches('\u{FEFF}');
        let payload: crate::models::SyncPayload = serde_json::from_str(clean)?;
        self.db_lock()?.merge_sync_payload(&payload)
    }

    pub fn start_lan_sync_server(&self, port: u16) -> Result<String, NihonGoError> {
        let mut srv_guard = self.sync_server.lock().map_err(|_| NihonGoError::Sync {
            msg: "Sync server lock poisoned".into(),
        })?;
        if let Some(existing) = srv_guard.as_ref() {
            let ip = existing
                .local_ips
                .first()
                .cloned()
                .unwrap_or_else(|| "127.0.0.1".into());
            return Ok(format!("{}:{}", ip, existing.port));
        }
        let srv = LanSyncServer::start_with_apk(
            Arc::clone(&self.db),
            port,
            Arc::clone(&self.apk_provider),
        )?;
        let ip = srv
            .local_ips
            .first()
            .cloned()
            .unwrap_or_else(|| "127.0.0.1".into());
        let addr = format!("{}:{}", ip, srv.port);
        *srv_guard = Some(srv);
        Ok(addr)
    }

    pub fn stop_lan_sync_server(&self) -> Result<(), NihonGoError> {
        let mut srv_guard = self.sync_server.lock().map_err(|_| NihonGoError::Sync {
            msg: "Sync server lock poisoned".into(),
        })?;
        if let Some(mut srv) = srv_guard.take() {
            srv.stop();
        }
        Ok(())
    }

    pub fn sync_with_peer(&self, peer_addr: String) -> Result<SyncResult, NihonGoError> {
        sync::sync_with_peer(&self.db, &peer_addr)
    }
}

impl NihonGoCore {
    fn db_lock(&self) -> Result<std::sync::MutexGuard<'_, Database>, NihonGoError> {
        self.db.lock().map_err(|_| NihonGoError::Database {
            msg: "Database lock poisoned".into(),
        })
    }

    pub fn set_apk_provider(&self, cfg: Option<sync::ApkProviderConfig>) {
        if let Ok(mut guard) = self.apk_provider.lock() {
            *guard = cfg;
        }
    }

    pub fn get_apk_info(&self) -> sync::ApkInfoResponse {
        match self.apk_provider.lock() {
            Ok(guard) => sync::resolve_apk_info(&guard),
            Err(_) => sync::resolve_apk_info(&None),
        }
    }
}
