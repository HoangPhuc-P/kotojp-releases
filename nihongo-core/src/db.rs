use crate::confusables;
use crate::error::NihonGoError;
use crate::fsrs;
use crate::japanese::{
    compute_pitch_accent, normalize_romaji, parse_furigana, strip_vietnamese_diacritics,
};
use crate::kanji as kanji_algo;
use crate::models::{
    CardState, ConfusablePair, DailyStat, DashboardStats, HandwritingCandidate, KanjiEntry,
    LessonSummary, QuizQuestion, ReviewLogRecord, ReviewRating, SchedulePreview, SettingRecord,
    SrsCardRecord, StrokePoint, SyncPayload, SyncResult, VocabEntry,
};
use rand::seq::SliceRandom;
use rand::thread_rng;
use rusqlite::{params, Connection, OptionalExtension};
use serde::Deserialize;
use std::collections::{HashMap, HashSet};
use std::time::{SystemTime, UNIX_EPOCH};

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
struct RawVocab {
    id: String,
    lesson: i32,
    #[serde(default)]
    lesson_title: String,
    #[serde(default)]
    kanji: String,
    #[serde(default)]
    hiragana: String,
    #[serde(default)]
    romaji: String,
    #[serde(default)]
    hanviet: String,
    #[serde(default)]
    meaning: String,
    #[serde(default)]
    word_type: String,
    #[serde(default)]
    level: String,
    #[serde(default)]
    example_jp: String,
    #[serde(default)]
    example_romaji: String,
    #[serde(default)]
    example_vi: String,
    #[serde(default)]
    note: String,
    #[serde(default)]
    pitch_accent: String,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
struct LegacyUserProgress {
    #[serde(default)]
    favorites: Vec<String>,
    #[serde(default)]
    mastered: Vec<String>,
    show_furigana: Option<bool>,
    show_kanji: Option<bool>,
    show_meaning: Option<bool>,
    show_han_viet: Option<bool>,
    flashcard_direction: Option<i32>,
}

pub fn now_unix_sec() -> i64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs() as i64)
        .unwrap_or(0)
}

pub fn now_unix_ms() -> i64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_millis() as i64)
        .unwrap_or(0)
}

pub struct Database {
    conn: Connection,
}

impl Database {
    pub fn open(path: &str) -> Result<Self, NihonGoError> {
        let conn = if path == ":memory:" {
            Connection::open_in_memory()?
        } else {
            if let Some(parent) = std::path::Path::new(path).parent() {
                if !parent.as_os_str().is_empty() {
                    std::fs::create_dir_all(parent)?;
                }
            }
            Connection::open(path)?
        };
        let db = Self { conn };
        db.init_schema()?;
        Ok(db)
    }

    fn init_schema(&self) -> Result<(), NihonGoError> {
        self.conn.execute_batch(
            "
            PRAGMA journal_mode = WAL;
            PRAGMA synchronous = NORMAL;
            PRAGMA foreign_keys = ON;

            CREATE TABLE IF NOT EXISTS vocab (
                id TEXT PRIMARY KEY,
                lesson INTEGER NOT NULL,
                lesson_title TEXT NOT NULL,
                kanji TEXT NOT NULL,
                hiragana TEXT NOT NULL,
                romaji TEXT NOT NULL,
                romaji_norm TEXT NOT NULL,
                hanviet TEXT NOT NULL,
                hanviet_norm TEXT NOT NULL,
                meaning TEXT NOT NULL,
                meaning_norm TEXT NOT NULL,
                word_type TEXT NOT NULL,
                level TEXT NOT NULL,
                example_jp TEXT NOT NULL,
                example_romaji TEXT NOT NULL,
                example_vi TEXT NOT NULL,
                note TEXT NOT NULL,
                pitch_accent TEXT NOT NULL DEFAULT '',
                furigana_json TEXT NOT NULL DEFAULT '[]'
            );

            CREATE INDEX IF NOT EXISTS idx_vocab_lesson ON vocab(lesson);

            CREATE VIRTUAL TABLE IF NOT EXISTS vocab_fts USING fts5(
                id UNINDEXED,
                kanji,
                hiragana,
                romaji_norm,
                hanviet_norm,
                meaning_norm,
                example_jp,
                note,
                tokenize='unicode61'
            );

            CREATE TABLE IF NOT EXISTS kanji (
                kanji TEXT PRIMARY KEY,
                soumatome_index INTEGER,
                soumatome_page INTEGER,
                hanviet TEXT NOT NULL,
                onyomi TEXT NOT NULL,
                kunyomi TEXT NOT NULL,
                meaning_vi TEXT NOT NULL,
                stroke_count INTEGER NOT NULL DEFAULT 0,
                radical TEXT NOT NULL DEFAULT '',
                strokes_svg TEXT NOT NULL DEFAULT '[]',
                level TEXT NOT NULL DEFAULT 'N3'
            );

            CREATE TABLE IF NOT EXISTS confusable_pairs (
                id TEXT PRIMARY KEY,
                title TEXT NOT NULL,
                category TEXT NOT NULL,
                word_a_kanji TEXT NOT NULL,
                word_a_reading TEXT NOT NULL,
                word_a_hanviet TEXT NOT NULL,
                word_a_summary TEXT NOT NULL,
                word_a_example TEXT NOT NULL,
                word_a_vocab_id TEXT,
                word_b_kanji TEXT NOT NULL,
                word_b_reading TEXT NOT NULL,
                word_b_hanviet TEXT NOT NULL,
                word_b_summary TEXT NOT NULL,
                word_b_example TEXT NOT NULL,
                word_b_vocab_id TEXT,
                tip TEXT NOT NULL
            );

            CREATE TABLE IF NOT EXISTS srs_cards (
                vocab_id TEXT PRIMARY KEY,
                state INTEGER NOT NULL DEFAULT 0,
                stability REAL NOT NULL DEFAULT 0.0,
                difficulty REAL NOT NULL DEFAULT 0.0,
                elapsed_days INTEGER NOT NULL DEFAULT 0,
                scheduled_days INTEGER NOT NULL DEFAULT 0,
                reps INTEGER NOT NULL DEFAULT 0,
                lapses INTEGER NOT NULL DEFAULT 0,
                due_at INTEGER NOT NULL DEFAULT 0,
                last_review INTEGER NOT NULL DEFAULT 0,
                is_favorite INTEGER NOT NULL DEFAULT 0,
                is_mastered INTEGER NOT NULL DEFAULT 0,
                updated_at INTEGER NOT NULL DEFAULT 0
            );

            CREATE INDEX IF NOT EXISTS idx_srs_due ON srs_cards(due_at, state);

            CREATE TABLE IF NOT EXISTS review_logs (
                id TEXT PRIMARY KEY,
                vocab_id TEXT NOT NULL,
                rating INTEGER NOT NULL,
                state_before INTEGER NOT NULL,
                elapsed_days INTEGER NOT NULL,
                scheduled_days INTEGER NOT NULL,
                reviewed_at INTEGER NOT NULL,
                duration_ms INTEGER NOT NULL DEFAULT 0
            );

            CREATE INDEX IF NOT EXISTS idx_logs_time ON review_logs(reviewed_at);

            CREATE TABLE IF NOT EXISTS app_settings (
                key TEXT PRIMARY KEY,
                value TEXT NOT NULL,
                updated_at INTEGER NOT NULL DEFAULT 0
            );
            ",
        )?;

        self.ensure_device_id()?;
        self.seed_confusable_pairs()?;
        Ok(())
    }

    fn ensure_device_id(&self) -> Result<String, NihonGoError> {
        if let Some(id) = self.get_setting("device_id")? {
            return Ok(id);
        }
        let id = format!("dev_{:x}_{:x}", now_unix_ms(), rand::random::<u32>());
        self.set_setting("device_id", &id)?;
        Ok(id)
    }

    pub fn get_device_id(&self) -> Result<String, NihonGoError> {
        self.ensure_device_id()
    }

    pub fn get_setting(&self, key: &str) -> Result<Option<String>, NihonGoError> {
        let val = self
            .conn
            .query_row(
                "SELECT value FROM app_settings WHERE key = ?1",
                params![key],
                |r| r.get(0),
            )
            .optional()?;
        Ok(val)
    }

    pub fn set_setting(&self, key: &str, value: &str) -> Result<(), NihonGoError> {
        let now = now_unix_ms();
        self.conn.execute(
            "INSERT INTO app_settings (key, value, updated_at) VALUES (?1, ?2, ?3)
             ON CONFLICT(key) DO UPDATE SET value = excluded.value, updated_at = excluded.updated_at",
            params![key, value, now],
        )?;
        Ok(())
    }

    pub fn seed_confusable_pairs(&self) -> Result<(), NihonGoError> {
        let count: i64 = self
            .conn
            .query_row("SELECT COUNT(*) FROM confusable_pairs", [], |r| r.get(0))?;
        if count > 0 {
            return Ok(());
        }
        let pairs = confusables::builtin_confusable_pairs();
        let tx = self.conn.unchecked_transaction()?;
        {
            let mut stmt = tx.prepare(
                "INSERT OR REPLACE INTO confusable_pairs
                 (id, title, category, word_a_kanji, word_a_reading, word_a_hanviet, word_a_summary, word_a_example, word_a_vocab_id,
                  word_b_kanji, word_b_reading, word_b_hanviet, word_b_summary, word_b_example, word_b_vocab_id, tip)
                 VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12, ?13, ?14, ?15, ?16)",
            )?;
            for p in &pairs {
                stmt.execute(params![
                    p.id,
                    p.title,
                    p.category,
                    p.word_a_kanji,
                    p.word_a_reading,
                    p.word_a_hanviet,
                    p.word_a_summary,
                    p.word_a_example,
                    p.word_a_vocab_id,
                    p.word_b_kanji,
                    p.word_b_reading,
                    p.word_b_hanviet,
                    p.word_b_summary,
                    p.word_b_example,
                    p.word_b_vocab_id,
                    p.tip
                ])?;
            }
        }
        tx.commit()?;
        Ok(())
    }

    pub fn import_vocab_json(&self, json_str: &str) -> Result<i32, NihonGoError> {
        let clean = json_str.trim_start_matches('\u{FEFF}');
        let items: Vec<RawVocab> = serde_json::from_str(clean)?;
        let tx = self.conn.unchecked_transaction()?;
        {
            tx.execute("DELETE FROM vocab_fts", [])?;
            let mut stmt = tx.prepare(
                "INSERT OR REPLACE INTO vocab
                 (id, lesson, lesson_title, kanji, hiragana, romaji, romaji_norm, hanviet, hanviet_norm,
                  meaning, meaning_norm, word_type, level, example_jp, example_romaji, example_vi, note, pitch_accent, furigana_json)
                 VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12, ?13, ?14, ?15, ?16, ?17, ?18, ?19)",
            )?;
            let mut fts_stmt = tx.prepare(
                "INSERT INTO vocab_fts (id, kanji, hiragana, romaji_norm, hanviet_norm, meaning_norm, example_jp, note)
                 VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8)",
            )?;
            let mut srs_stmt = tx.prepare(
                "INSERT OR IGNORE INTO srs_cards (vocab_id, state, stability, difficulty, elapsed_days, scheduled_days, reps, lapses, due_at, last_review, is_favorite, is_mastered, updated_at)
                 VALUES (?1, 0, 0.0, 0.0, 0, 0, 0, 0, 0, 0, 0, 0, 0)",
            )?;

            for item in &items {
                let romaji_norm = normalize_romaji(&item.romaji);
                let hanviet_norm = strip_vietnamese_diacritics(&item.hanviet);
                let meaning_norm = strip_vietnamese_diacritics(&item.meaning);
                let furi_json =
                    serde_json::to_string(&parse_furigana(&item.kanji, &item.hiragana))?;
                let pitch = if item.pitch_accent.is_empty() {
                    let morae = compute_pitch_accent(&item.hiragana, "");
                    let drop_pos = morae
                        .iter()
                        .position(|m| m.drop_after)
                        .map(|i| (i + 1).to_string())
                        .unwrap_or_else(|| "0".to_string());
                    drop_pos
                } else {
                    item.pitch_accent.clone()
                };

                stmt.execute(params![
                    item.id,
                    item.lesson,
                    item.lesson_title,
                    item.kanji,
                    item.hiragana,
                    item.romaji,
                    romaji_norm,
                    item.hanviet,
                    hanviet_norm,
                    item.meaning,
                    meaning_norm,
                    item.word_type,
                    item.level,
                    item.example_jp,
                    item.example_romaji,
                    item.example_vi,
                    item.note,
                    pitch,
                    furi_json,
                ])?;
                fts_stmt.execute(params![
                    item.id,
                    item.kanji,
                    item.hiragana,
                    format!("{} {}", item.romaji, romaji_norm),
                    hanviet_norm,
                    meaning_norm,
                    item.example_jp,
                    strip_vietnamese_diacritics(&item.note),
                ])?;
                srs_stmt.execute(params![item.id])?;
            }
        }
        tx.commit()?;
        Ok(items.len() as i32)
    }

    pub fn import_kanji_json(&self, json_str: &str) -> Result<i32, NihonGoError> {
        let clean = json_str.trim_start_matches('\u{FEFF}');
        let items: Vec<KanjiEntry> = serde_json::from_str(clean)?;
        let tx = self.conn.unchecked_transaction()?;
        {
            let mut stmt = tx.prepare(
                "INSERT OR REPLACE INTO kanji
                 (kanji, soumatome_index, soumatome_page, hanviet, onyomi, kunyomi, meaning_vi, stroke_count, radical, strokes_svg, level)
                 VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11)",
            )?;
            for item in &items {
                let strokes_json = serde_json::to_string(&item.strokes_svg)?;
                stmt.execute(params![
                    item.kanji,
                    item.soumatome_index,
                    item.soumatome_page,
                    item.hanviet,
                    item.onyomi,
                    item.kunyomi,
                    item.meaning_vi,
                    item.stroke_count,
                    item.radical,
                    strokes_json,
                    item.level,
                ])?;
            }
        }
        tx.commit()?;
        Ok(items.len() as i32)
    }

    pub fn import_legacy_progress_json(&self, json_str: &str) -> Result<i32, NihonGoError> {
        let clean = json_str.trim_start_matches('\u{FEFF}');
        let prog: LegacyUserProgress = serde_json::from_str(clean)?;
        let now_s = now_unix_sec();
        let now_m = now_s * 1000;
        let mut updated = 0i32;

        let tx = self.conn.unchecked_transaction()?;
        for vid in &prog.favorites {
            let n = tx.execute(
                "INSERT INTO srs_cards (vocab_id, is_favorite, updated_at) VALUES (?1, 1, ?2)
                 ON CONFLICT(vocab_id) DO UPDATE SET is_favorite = 1, updated_at = MAX(updated_at, excluded.updated_at)",
                params![vid, now_m],
            )?;
            updated += n as i32;
        }
        for vid in &prog.mastered {
            let n = tx.execute(
                "INSERT INTO srs_cards (vocab_id, state, stability, difficulty, scheduled_days, reps, due_at, last_review, is_mastered, updated_at)
                 VALUES (?1, 2, 7.0, 4.5, 7, 1, ?2, ?3, 1, ?4)
                 ON CONFLICT(vocab_id) DO UPDATE SET
                    is_mastered = 1,
                    state = CASE WHEN srs_cards.state = 0 THEN 2 ELSE srs_cards.state END,
                    stability = CASE WHEN srs_cards.stability <= 0.0 THEN 7.0 ELSE srs_cards.stability END,
                    difficulty = CASE WHEN srs_cards.difficulty <= 0.0 THEN 4.5 ELSE srs_cards.difficulty END,
                    scheduled_days = CASE WHEN srs_cards.scheduled_days = 0 THEN 7 ELSE srs_cards.scheduled_days END,
                    due_at = CASE WHEN srs_cards.due_at = 0 THEN excluded.due_at ELSE srs_cards.due_at END,
                    updated_at = MAX(srs_cards.updated_at, excluded.updated_at)",
                params![vid, now_s + 7 * 86_400, now_s, now_m],
            )?;
            updated += n as i32;
        }
        tx.commit()?;

        if let Some(v) = prog.show_furigana {
            self.set_setting("show_furigana", if v { "true" } else { "false" })?;
        }
        if let Some(v) = prog.show_kanji {
            self.set_setting("show_kanji", if v { "true" } else { "false" })?;
        }
        if let Some(v) = prog.show_meaning {
            self.set_setting("show_meaning", if v { "true" } else { "false" })?;
        }
        if let Some(v) = prog.show_han_viet {
            self.set_setting("show_han_viet", if v { "true" } else { "false" })?;
        }
        if let Some(v) = prog.flashcard_direction {
            self.set_setting("flashcard_direction", &v.to_string())?;
        }

        Ok(updated)
    }

    pub fn vocab_count(&self) -> Result<i32, NihonGoError> {
        let c: i32 = self
            .conn
            .query_row("SELECT COUNT(*) FROM vocab", [], |r| r.get(0))?;
        Ok(c)
    }

    pub fn kanji_count(&self) -> Result<i32, NihonGoError> {
        let c: i32 = self
            .conn
            .query_row("SELECT COUNT(*) FROM kanji", [], |r| r.get(0))?;
        Ok(c)
    }

    /// Fast search using FTS5 prefix tokens + CJK/romaji substring fallback.
    /// `lesson_filter`: `-1` for all.
    /// `status_filter`: `0=All, 1=Favorite, 2=Due, 3=Mastered, 4=Unlearned`.
    pub fn search_vocab(
        &self,
        query: &str,
        lesson_filter: i32,
        status_filter: i32,
        limit: i32,
    ) -> Result<Vec<VocabEntry>, NihonGoError> {
        let q = query.trim();
        let now = now_unix_sec();
        let max_rows = limit.clamp(1, 1000);

        if q.is_empty() {
            let mut sql = String::from(
                "SELECT v.id, v.lesson, v.lesson_title, v.kanji, v.hiragana, v.romaji, v.hanviet,
                        v.meaning, v.word_type, v.level, v.example_jp, v.example_romaji, v.example_vi,
                        v.note, v.pitch_accent,
                        COALESCE(s.is_favorite, 0), COALESCE(s.is_mastered, 0), COALESCE(s.state, 0),
                        COALESCE(s.due_at, 0), COALESCE(s.reps, 0), COALESCE(s.lapses, 0),
                        COALESCE(s.stability, 0.0), COALESCE(s.difficulty, 0.0)
                 FROM vocab v
                 LEFT JOIN srs_cards s ON v.id = s.vocab_id
                 WHERE 1=1 ",
            );
            append_filters(&mut sql, lesson_filter, status_filter, now);
            sql.push_str(" ORDER BY v.lesson ASC, v.id ASC LIMIT ?1");
            let mut stmt = self.conn.prepare(&sql)?;
            let rows = stmt.query_map(params![max_rows], map_vocab_row)?;
            let mut out = Vec::new();
            for r in rows {
                out.push(r?);
            }
            return Ok(out);
        }

        // 1. Try FTS5 for word/prefix search
        let q_norm = strip_vietnamese_diacritics(q);
        let q_romaji = normalize_romaji(&q_norm);
        let fts_query = build_fts_query(&q_norm, &q_romaji);

        let mut seen = HashSet::new();
        let mut results = Vec::new();

        if !fts_query.is_empty() {
            let mut sql = String::from(
                "SELECT v.id, v.lesson, v.lesson_title, v.kanji, v.hiragana, v.romaji, v.hanviet,
                        v.meaning, v.word_type, v.level, v.example_jp, v.example_romaji, v.example_vi,
                        v.note, v.pitch_accent,
                        COALESCE(s.is_favorite, 0), COALESCE(s.is_mastered, 0), COALESCE(s.state, 0),
                        COALESCE(s.due_at, 0), COALESCE(s.reps, 0), COALESCE(s.lapses, 0),
                        COALESCE(s.stability, 0.0), COALESCE(s.difficulty, 0.0)
                 FROM vocab_fts f
                 JOIN vocab v ON v.id = f.id
                 LEFT JOIN srs_cards s ON v.id = s.vocab_id
                 WHERE vocab_fts MATCH ?1 ",
            );
            append_filters(&mut sql, lesson_filter, status_filter, now);
            sql.push_str(" ORDER BY bm25(vocab_fts) LIMIT ?2");
            if let Ok(mut stmt) = self.conn.prepare(&sql) {
                if let Ok(rows) = stmt.query_map(params![fts_query, max_rows], map_vocab_row) {
                    for r in rows.flatten() {
                        if seen.insert(r.id.clone()) {
                            results.push(r);
                        }
                    }
                }
            }
        }

        // 2. Supplement with exact/substring CJK or romaji match (important for single kanji chars inside compounds)
        if (results.len() as i32) < max_rows {
            let like_raw = format!("%{}%", q);
            let like_norm = format!("%{}%", q_norm);
            let like_romaji = if q_romaji.is_empty() {
                like_norm.clone()
            } else {
                format!("%{}%", q_romaji)
            };
            let mut sql = String::from(
                "SELECT v.id, v.lesson, v.lesson_title, v.kanji, v.hiragana, v.romaji, v.hanviet,
                        v.meaning, v.word_type, v.level, v.example_jp, v.example_romaji, v.example_vi,
                        v.note, v.pitch_accent,
                        COALESCE(s.is_favorite, 0), COALESCE(s.is_mastered, 0), COALESCE(s.state, 0),
                        COALESCE(s.due_at, 0), COALESCE(s.reps, 0), COALESCE(s.lapses, 0),
                        COALESCE(s.stability, 0.0), COALESCE(s.difficulty, 0.0)
                 FROM vocab v
                 LEFT JOIN srs_cards s ON v.id = s.vocab_id
                 WHERE (v.kanji LIKE ?1 OR v.hiragana LIKE ?1 OR v.romaji_norm LIKE ?2
                        OR v.hanviet_norm LIKE ?3 OR v.meaning_norm LIKE ?3 OR v.example_jp LIKE ?1) ",
            );
            append_filters(&mut sql, lesson_filter, status_filter, now);
            sql.push_str(" ORDER BY CASE WHEN v.kanji = ?4 OR v.hiragana = ?4 THEN 0 ELSE 1 END, v.lesson ASC LIMIT ?5");

            let mut stmt = self.conn.prepare(&sql)?;
            let rows = stmt.query_map(
                params![like_raw, like_romaji, like_norm, q, max_rows],
                map_vocab_row,
            )?;
            for r in rows {
                let item = r?;
                if seen.insert(item.id.clone()) {
                    results.push(item);
                    if results.len() as i32 >= max_rows {
                        break;
                    }
                }
            }
        }

        Ok(results)
    }

    pub fn get_vocab_by_id(&self, vocab_id: &str) -> Result<Option<VocabEntry>, NihonGoError> {
        let mut stmt = self.conn.prepare(
            "SELECT v.id, v.lesson, v.lesson_title, v.kanji, v.hiragana, v.romaji, v.hanviet,
                    v.meaning, v.word_type, v.level, v.example_jp, v.example_romaji, v.example_vi,
                    v.note, v.pitch_accent,
                    COALESCE(s.is_favorite, 0), COALESCE(s.is_mastered, 0), COALESCE(s.state, 0),
                    COALESCE(s.due_at, 0), COALESCE(s.reps, 0), COALESCE(s.lapses, 0),
                    COALESCE(s.stability, 0.0), COALESCE(s.difficulty, 0.0)
             FROM vocab v
             LEFT JOIN srs_cards s ON v.id = s.vocab_id
             WHERE v.id = ?1",
        )?;
        Ok(stmt
            .query_row(params![vocab_id], map_vocab_row)
            .optional()?)
    }

    pub fn get_vocab_by_kanji(
        &self,
        kanji_char: &str,
        limit: i32,
    ) -> Result<Vec<VocabEntry>, NihonGoError> {
        let pattern = format!("%{}%", kanji_char);
        let mut stmt = self.conn.prepare(
            "SELECT v.id, v.lesson, v.lesson_title, v.kanji, v.hiragana, v.romaji, v.hanviet,
                    v.meaning, v.word_type, v.level, v.example_jp, v.example_romaji, v.example_vi,
                    v.note, v.pitch_accent,
                    COALESCE(s.is_favorite, 0), COALESCE(s.is_mastered, 0), COALESCE(s.state, 0),
                    COALESCE(s.due_at, 0), COALESCE(s.reps, 0), COALESCE(s.lapses, 0),
                    COALESCE(s.stability, 0.0), COALESCE(s.difficulty, 0.0)
             FROM vocab v
             LEFT JOIN srs_cards s ON v.id = s.vocab_id
             WHERE v.kanji LIKE ?1 OR v.example_jp LIKE ?1
             ORDER BY CASE WHEN v.kanji LIKE ?1 THEN 0 ELSE 1 END, v.lesson ASC
             LIMIT ?2",
        )?;
        let rows = stmt.query_map(params![pattern, limit], map_vocab_row)?;
        let mut out = Vec::new();
        for r in rows {
            out.push(r?);
        }
        Ok(out)
    }

    pub fn toggle_favorite(&self, vocab_id: &str) -> Result<bool, NihonGoError> {
        let now = now_unix_ms();
        let cur: i32 = self
            .conn
            .query_row(
                "SELECT COALESCE(is_favorite, 0) FROM srs_cards WHERE vocab_id = ?1",
                params![vocab_id],
                |r| r.get(0),
            )
            .optional()?
            .unwrap_or(0);
        let next = if cur == 0 { 1 } else { 0 };
        self.conn.execute(
            "INSERT INTO srs_cards (vocab_id, is_favorite, updated_at) VALUES (?1, ?2, ?3)
             ON CONFLICT(vocab_id) DO UPDATE SET is_favorite = excluded.is_favorite, updated_at = excluded.updated_at",
            params![vocab_id, next, now],
        )?;
        Ok(next == 1)
    }

    pub fn toggle_mastered(&self, vocab_id: &str) -> Result<bool, NihonGoError> {
        let now_s = now_unix_sec();
        let now_m = now_s * 1000;
        let cur: i32 = self
            .conn
            .query_row(
                "SELECT COALESCE(is_mastered, 0) FROM srs_cards WHERE vocab_id = ?1",
                params![vocab_id],
                |r| r.get(0),
            )
            .optional()?
            .unwrap_or(0);
        let next = if cur == 0 { 1 } else { 0 };
        if next == 1 {
            self.conn.execute(
                "INSERT INTO srs_cards (vocab_id, state, stability, difficulty, scheduled_days, reps, due_at, last_review, is_mastered, updated_at)
                 VALUES (?1, 2, 7.0, 4.5, 7, 1, ?2, ?3, 1, ?4)
                 ON CONFLICT(vocab_id) DO UPDATE SET
                    is_mastered = 1,
                    state = CASE WHEN srs_cards.state = 0 THEN 2 ELSE srs_cards.state END,
                    stability = CASE WHEN srs_cards.stability <= 0.0 THEN 7.0 ELSE srs_cards.stability END,
                    due_at = CASE WHEN srs_cards.due_at <= ?3 THEN ?2 ELSE srs_cards.due_at END,
                    updated_at = ?4",
                params![vocab_id, now_s + 7 * 86_400, now_s, now_m],
            )?;
        } else {
            self.conn.execute(
                "UPDATE srs_cards SET is_mastered = 0, updated_at = ?2 WHERE vocab_id = ?1",
                params![vocab_id, now_m],
            )?;
        }
        Ok(next == 1)
    }

    fn get_or_default_card(&self, vocab_id: &str) -> Result<SrsCardRecord, NihonGoError> {
        let card = self
            .conn
            .query_row(
                "SELECT vocab_id, state, stability, difficulty, elapsed_days, scheduled_days,
                        reps, lapses, due_at, last_review, is_favorite, is_mastered, updated_at
                 FROM srs_cards WHERE vocab_id = ?1",
                params![vocab_id],
                map_srs_card_row,
            )
            .optional()?;
        Ok(card.unwrap_or(SrsCardRecord {
            vocab_id: vocab_id.to_string(),
            state: 0,
            stability: 0.0,
            difficulty: 0.0,
            elapsed_days: 0,
            scheduled_days: 0,
            reps: 0,
            lapses: 0,
            due_at: 0,
            last_review: 0,
            is_favorite: false,
            is_mastered: false,
            updated_at: 0,
        }))
    }

    pub fn preview_card_schedule(
        &self,
        vocab_id: &str,
        now_sec: Option<i64>,
    ) -> Result<SchedulePreview, NihonGoError> {
        let card = self.get_or_default_card(vocab_id)?;
        let now = now_sec.unwrap_or_else(now_unix_sec);
        Ok(fsrs::preview_schedule(&card, now))
    }

    pub fn submit_review(
        &self,
        vocab_id: &str,
        rating: ReviewRating,
        duration_ms: i64,
        now_sec: Option<i64>,
    ) -> Result<SrsCardRecord, NihonGoError> {
        let now = now_sec.unwrap_or_else(now_unix_sec);
        let cur = self.get_or_default_card(vocab_id)?;
        let next = fsrs::schedule_review(&cur, rating, now);
        let device_id = self.get_device_id()?;
        let log_id = format!("{}_{}_{:x}", device_id, now * 1000, rand::random::<u32>());

        let tx = self.conn.unchecked_transaction()?;
        tx.execute(
            "INSERT INTO srs_cards
             (vocab_id, state, stability, difficulty, elapsed_days, scheduled_days, reps, lapses, due_at, last_review, is_favorite, is_mastered, updated_at)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12, ?13)
             ON CONFLICT(vocab_id) DO UPDATE SET
               state = excluded.state,
               stability = excluded.stability,
               difficulty = excluded.difficulty,
               elapsed_days = excluded.elapsed_days,
               scheduled_days = excluded.scheduled_days,
               reps = excluded.reps,
               lapses = excluded.lapses,
               due_at = excluded.due_at,
               last_review = excluded.last_review,
               is_mastered = excluded.is_mastered,
               updated_at = excluded.updated_at",
            params![
                next.vocab_id,
                next.state,
                next.stability,
                next.difficulty,
                next.elapsed_days,
                next.scheduled_days,
                next.reps,
                next.lapses,
                next.due_at,
                next.last_review,
                if next.is_favorite { 1 } else { 0 },
                if next.is_mastered { 1 } else { 0 },
                next.updated_at,
            ],
        )?;
        tx.execute(
            "INSERT INTO review_logs (id, vocab_id, rating, state_before, elapsed_days, scheduled_days, reviewed_at, duration_ms)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8)",
            params![
                log_id,
                vocab_id,
                rating.as_i32(),
                cur.state,
                next.elapsed_days,
                next.scheduled_days,
                now,
                duration_ms,
            ],
        )?;
        tx.commit()?;
        Ok(next)
    }

    pub fn get_due_cards(
        &self,
        lesson_filter: i32,
        new_limit: i32,
        total_limit: i32,
        now_sec: Option<i64>,
    ) -> Result<Vec<VocabEntry>, NihonGoError> {
        let now = now_sec.unwrap_or_else(now_unix_sec);
        let mut out = Vec::new();
        let mut seen = HashSet::new();

        // 1. Due Learning/Review/Relearning cards first
        let mut sql_due = String::from(
            "SELECT v.id, v.lesson, v.lesson_title, v.kanji, v.hiragana, v.romaji, v.hanviet,
                    v.meaning, v.word_type, v.level, v.example_jp, v.example_romaji, v.example_vi,
                    v.note, v.pitch_accent,
                    COALESCE(s.is_favorite, 0), COALESCE(s.is_mastered, 0), COALESCE(s.state, 0),
                    COALESCE(s.due_at, 0), COALESCE(s.reps, 0), COALESCE(s.lapses, 0),
                    COALESCE(s.stability, 0.0), COALESCE(s.difficulty, 0.0)
             FROM vocab v
             JOIN srs_cards s ON v.id = s.vocab_id
             WHERE s.state != 0 AND s.due_at <= ?1 ",
        );
        if lesson_filter != -1 {
            sql_due.push_str(&format!(" AND v.lesson = {} ", lesson_filter));
        }
        sql_due.push_str(" ORDER BY s.due_at ASC LIMIT ?2");

        {
            let mut stmt = self.conn.prepare(&sql_due)?;
            let rows = stmt.query_map(params![now, total_limit], map_vocab_row)?;
            for r in rows {
                let item = r?;
                if seen.insert(item.id.clone()) {
                    out.push(item);
                }
            }
        }

        // 2. Fill remaining quota with New cards
        let remaining = (total_limit - out.len() as i32).min(new_limit);
        if remaining > 0 {
            let mut sql_new = String::from(
                "SELECT v.id, v.lesson, v.lesson_title, v.kanji, v.hiragana, v.romaji, v.hanviet,
                        v.meaning, v.word_type, v.level, v.example_jp, v.example_romaji, v.example_vi,
                        v.note, v.pitch_accent,
                        COALESCE(s.is_favorite, 0), COALESCE(s.is_mastered, 0), COALESCE(s.state, 0),
                        COALESCE(s.due_at, 0), COALESCE(s.reps, 0), COALESCE(s.lapses, 0),
                        COALESCE(s.stability, 0.0), COALESCE(s.difficulty, 0.0)
                 FROM vocab v
                 LEFT JOIN srs_cards s ON v.id = s.vocab_id
                 WHERE COALESCE(s.state, 0) = 0 ",
            );
            if lesson_filter != -1 {
                sql_new.push_str(&format!(" AND v.lesson = {} ", lesson_filter));
            }
            sql_new.push_str(" ORDER BY v.lesson ASC, v.id ASC LIMIT ?1");
            let mut stmt = self.conn.prepare(&sql_new)?;
            let rows = stmt.query_map(params![remaining], map_vocab_row)?;
            for r in rows {
                let item = r?;
                if seen.insert(item.id.clone()) {
                    out.push(item);
                }
            }
        }

        Ok(out)
    }

    pub fn get_lesson_summaries(
        &self,
        now_sec: Option<i64>,
    ) -> Result<Vec<LessonSummary>, NihonGoError> {
        let now = now_sec.unwrap_or_else(now_unix_sec);
        let mut stmt = self.conn.prepare(
            "SELECT v.lesson,
                    MIN(v.lesson_title),
                    COUNT(*),
                    SUM(CASE WHEN COALESCE(s.is_mastered, 0) = 1 THEN 1 ELSE 0 END),
                    SUM(CASE WHEN COALESCE(s.state, 0) != 0 AND COALESCE(s.due_at, 0) <= ?1 THEN 1 ELSE 0 END),
                    SUM(CASE WHEN COALESCE(s.is_favorite, 0) = 1 THEN 1 ELSE 0 END)
             FROM vocab v
             LEFT JOIN srs_cards s ON v.id = s.vocab_id
             GROUP BY v.lesson
             ORDER BY v.lesson ASC",
        )?;
        let rows = stmt.query_map(params![now], |r| {
            Ok(LessonSummary {
                lesson: r.get(0)?,
                title: r.get(1)?,
                total: r.get(2)?,
                mastered: r.get(3)?,
                due: r.get(4)?,
                favorites: r.get(5)?,
            })
        })?;
        let mut out = Vec::new();
        for r in rows {
            out.push(r?);
        }
        Ok(out)
    }

    pub fn get_leech_words(&self, limit: i32) -> Result<Vec<VocabEntry>, NihonGoError> {
        let mut stmt = self.conn.prepare(
            "SELECT v.id, v.lesson, v.lesson_title, v.kanji, v.hiragana, v.romaji, v.hanviet,
                    v.meaning, v.word_type, v.level, v.example_jp, v.example_romaji, v.example_vi,
                    v.note, v.pitch_accent,
                    s.is_favorite, s.is_mastered, s.state, s.due_at, s.reps, s.lapses,
                    s.stability, s.difficulty
             FROM vocab v
             JOIN srs_cards s ON v.id = s.vocab_id
             WHERE s.lapses >= 2
             ORDER BY s.lapses DESC, s.difficulty DESC
             LIMIT ?1",
        )?;
        let rows = stmt.query_map(params![limit], map_vocab_row)?;
        let mut out = Vec::new();
        for r in rows {
            out.push(r?);
        }
        Ok(out)
    }

    pub fn get_dashboard_stats(
        &self,
        now_sec: Option<i64>,
    ) -> Result<DashboardStats, NihonGoError> {
        let now = now_sec.unwrap_or_else(now_unix_sec);
        let total_vocab = self.vocab_count()?;
        let total_kanji = self.kanji_count()?;
        let total_lessons: i32 =
            self.conn
                .query_row("SELECT COUNT(DISTINCT lesson) FROM vocab", [], |r| r.get(0))?;
        let due_count: i32 = self.conn.query_row(
            "SELECT COUNT(*) FROM srs_cards WHERE state != 0 AND due_at <= ?1",
            params![now],
            |r| r.get(0),
        )?;
        let new_count: i32 = self.conn.query_row(
            "SELECT COUNT(*) FROM vocab v LEFT JOIN srs_cards s ON v.id = s.vocab_id WHERE COALESCE(s.state, 0) = 0",
            [],
            |r| r.get(0),
        )?;
        let mastered_count: i32 = self.conn.query_row(
            "SELECT COUNT(*) FROM srs_cards WHERE is_mastered = 1",
            [],
            |r| r.get(0),
        )?;
        let favorite_count: i32 = self.conn.query_row(
            "SELECT COUNT(*) FROM srs_cards WHERE is_favorite = 1",
            [],
            |r| r.get(0),
        )?;
        let leech_count: i32 = self.conn.query_row(
            "SELECT COUNT(*) FROM srs_cards WHERE lapses >= 2",
            [],
            |r| r.get(0),
        )?;

        // Daily counts for last 30 days using SQLite date(..., 'unixepoch', 'localtime')
        let today_str: String = self.conn.query_row(
            "SELECT date(?1, 'unixepoch', 'localtime')",
            params![now],
            |r| r.get(0),
        )?;

        let mut day_counts: HashMap<String, i32> = HashMap::new();
        {
            let since = now - 35 * 86_400;
            let mut stmt = self.conn.prepare(
                "SELECT date(reviewed_at, 'unixepoch', 'localtime') AS d, COUNT(*)
                 FROM review_logs
                 WHERE reviewed_at >= ?1
                 GROUP BY d",
            )?;
            let rows = stmt.query_map(params![since], |r| {
                Ok((r.get::<_, String>(0)?, r.get::<_, i32>(1)?))
            })?;
            for r in rows {
                let (d, c) = r?;
                day_counts.insert(d, c);
            }
        }

        let reviewed_today = *day_counts.get(&today_str).unwrap_or(&0);

        let mut heatmap_30d = Vec::with_capacity(30);
        for offset in (0..30).rev() {
            let ts = now - offset * 86_400;
            let d_str: String = self.conn.query_row(
                "SELECT date(?1, 'unixepoch', 'localtime')",
                params![ts],
                |r| r.get(0),
            )?;
            let cnt = *day_counts.get(&d_str).unwrap_or(&0);
            heatmap_30d.push(DailyStat {
                date: d_str,
                count: cnt,
            });
        }

        // Compute consecutive streak ending today (or yesterday if today not yet reviewed)
        let mut streak = 0i32;
        for offset in 0..365 {
            let ts = now - offset * 86_400;
            let d_str: String = self.conn.query_row(
                "SELECT date(?1, 'unixepoch', 'localtime')",
                params![ts],
                |r| r.get(0),
            )?;
            let cnt = *day_counts.get(&d_str).unwrap_or(&0);
            if cnt > 0 {
                streak += 1;
            } else if offset == 0 {
                continue;
            } else {
                break;
            }
        }

        let (total_logs, pass_logs): (i64, i64) = self.conn.query_row(
            "SELECT COUNT(*), COALESCE(SUM(CASE WHEN rating >= 2 THEN 1 ELSE 0 END), 0) FROM review_logs",
            [],
            |r| Ok((r.get(0)?, r.get(1)?)),
        )?;
        let retention_rate = if total_logs > 0 {
            (pass_logs as f64 / total_logs as f64) * 100.0
        } else {
            100.0
        };

        Ok(DashboardStats {
            total_vocab,
            total_kanji,
            total_lessons,
            due_count,
            new_count,
            mastered_count,
            favorite_count,
            leech_count,
            reviewed_today,
            streak_days: streak,
            retention_rate,
            heatmap_30d,
        })
    }

    pub fn list_kanji(
        &self,
        query: &str,
        page_filter: i32,
        limit: i32,
    ) -> Result<Vec<KanjiEntry>, NihonGoError> {
        let q = query.trim();
        let q_norm = strip_vietnamese_diacritics(q);
        let mut sql = String::from(
            "SELECT kanji, soumatome_index, soumatome_page, hanviet, onyomi, kunyomi, meaning_vi, stroke_count, radical, strokes_svg, level
             FROM kanji WHERE 1=1 ",
        );
        if page_filter > 0 {
            sql.push_str(&format!(" AND soumatome_page = {} ", page_filter));
        }
        if !q.is_empty() {
            let safe_q = q.replace('\'', "''");
            let safe_qn = q_norm.replace('\'', "''");
            sql.push_str(&format!(
                " AND (kanji LIKE '%{0}%' OR onyomi LIKE '%{0}%' OR kunyomi LIKE '%{0}%' OR LOWER(hanviet) LIKE '%{1}%' OR LOWER(meaning_vi) LIKE '%{1}%') ",
                safe_q, safe_qn
            ));
        }
        sql.push_str(" ORDER BY COALESCE(soumatome_index, 9999) ASC, kanji ASC LIMIT ?1");
        let mut stmt = self.conn.prepare(&sql)?;
        let rows = stmt.query_map(params![limit.clamp(1, 500)], map_kanji_row)?;
        let mut out = Vec::new();
        for r in rows {
            out.push(r?);
        }
        Ok(out)
    }

    pub fn get_kanji(&self, ch: &str) -> Result<Option<KanjiEntry>, NihonGoError> {
        let mut stmt = self.conn.prepare(
            "SELECT kanji, soumatome_index, soumatome_page, hanviet, onyomi, kunyomi, meaning_vi, stroke_count, radical, strokes_svg, level
             FROM kanji WHERE kanji = ?1",
        )?;
        Ok(stmt.query_row(params![ch], map_kanji_row).optional()?)
    }

    pub fn recognize_handwriting(
        &self,
        strokes: &[Vec<StrokePoint>],
        limit: i32,
    ) -> Result<Vec<HandwritingCandidate>, NihonGoError> {
        let all = self.list_kanji("", -1, 500)?;
        Ok(kanji_algo::recognize_kanji(
            strokes,
            &all,
            limit.clamp(1, 15) as usize,
        ))
    }

    pub fn list_confusable_pairs(&self, query: &str) -> Result<Vec<ConfusablePair>, NihonGoError> {
        let mut stmt = self.conn.prepare(
            "SELECT id, title, category, word_a_kanji, word_a_reading, word_a_hanviet, word_a_summary, word_a_example, word_a_vocab_id,
                    word_b_kanji, word_b_reading, word_b_hanviet, word_b_summary, word_b_example, word_b_vocab_id, tip
             FROM confusable_pairs",
        )?;
        let rows = stmt.query_map([], |r| {
            Ok(ConfusablePair {
                id: r.get(0)?,
                title: r.get(1)?,
                category: r.get(2)?,
                word_a_kanji: r.get(3)?,
                word_a_reading: r.get(4)?,
                word_a_hanviet: r.get(5)?,
                word_a_summary: r.get(6)?,
                word_a_example: r.get(7)?,
                word_a_vocab_id: r.get(8)?,
                word_b_kanji: r.get(9)?,
                word_b_reading: r.get(10)?,
                word_b_hanviet: r.get(11)?,
                word_b_summary: r.get(12)?,
                word_b_example: r.get(13)?,
                word_b_vocab_id: r.get(14)?,
                tip: r.get(15)?,
            })
        })?;

        let q = query.trim();
        let q_norm = strip_vietnamese_diacritics(q);
        let mut out = Vec::new();
        for r in rows {
            let p = r?;
            if q.is_empty()
                || p.title.contains(q)
                || strip_vietnamese_diacritics(&p.title).contains(&q_norm)
                || strip_vietnamese_diacritics(&p.category).contains(&q_norm)
                || p.word_a_kanji.contains(q)
                || p.word_b_kanji.contains(q)
                || p.word_a_reading.contains(q)
                || p.word_b_reading.contains(q)
                || strip_vietnamese_diacritics(&p.tip).contains(&q_norm)
            {
                out.push(p);
            }
        }
        Ok(out)
    }

    pub fn generate_quiz(
        &self,
        lesson_filter: i32,
        mode: &str,
        count: i32,
    ) -> Result<Vec<QuizQuestion>, NihonGoError> {
        let pool = self.search_vocab("", lesson_filter, 0, 700)?;
        let all_pool = if pool.len() < 4 {
            self.search_vocab("", -1, 0, 700)?
        } else {
            pool.clone()
        };
        if pool.is_empty() || all_pool.len() < 4 {
            return Ok(vec![]);
        }

        let mut rng = thread_rng();
        let mut candidates = pool.clone();
        candidates.shuffle(&mut rng);
        candidates.truncate(count.clamp(1, 50) as usize);

        let mut questions = Vec::new();
        for target in candidates {
            let mut distractors: Vec<&VocabEntry> =
                all_pool.iter().filter(|v| v.id != target.id).collect();
            distractors.shuffle(&mut rng);

            match mode {
                "reading" => {
                    let mut opts: Vec<String> = distractors
                        .iter()
                        .map(|d| d.hiragana.clone())
                        .filter(|h| h != &target.hiragana)
                        .take(3)
                        .collect();
                    if opts.len() < 3 {
                        continue;
                    }
                    opts.push(target.hiragana.clone());
                    opts.shuffle(&mut rng);
                    let idx = opts.iter().position(|x| x == &target.hiragana).unwrap_or(0) as i32;
                    questions.push(QuizQuestion {
                        vocab_id: target.id.clone(),
                        mode: "reading".to_string(),
                        prompt: target.kanji.clone(),
                        sub_prompt: format!("Hán Việt: {}", target.hanviet),
                        correct_answer: target.hiragana.clone(),
                        options: opts,
                        correct_index: idx,
                        hint: target.meaning.clone(),
                    });
                }
                "fill_blank" => {
                    let blanked = if !target.example_jp.is_empty()
                        && target.example_jp.contains(&target.kanji)
                    {
                        target.example_jp.replace(&target.kanji, "（＿＿＿）")
                    } else if !target.example_jp.is_empty() {
                        format!("{} — [{}]", target.example_jp, target.meaning)
                    } else {
                        format!("Nghĩa: {}", target.meaning)
                    };
                    let mut opts: Vec<String> = distractors
                        .iter()
                        .map(|d| d.kanji.clone())
                        .filter(|k| k != &target.kanji)
                        .take(3)
                        .collect();
                    if opts.len() < 3 {
                        continue;
                    }
                    opts.push(target.kanji.clone());
                    opts.shuffle(&mut rng);
                    let idx = opts.iter().position(|x| x == &target.kanji).unwrap_or(0) as i32;
                    questions.push(QuizQuestion {
                        vocab_id: target.id.clone(),
                        mode: "fill_blank".to_string(),
                        prompt: blanked,
                        sub_prompt: target.example_vi.clone(),
                        correct_answer: target.kanji.clone(),
                        options: opts,
                        correct_index: idx,
                        hint: format!("{} ({})", target.hiragana, target.hanviet),
                    });
                }
                "listening" => {
                    let mut opts: Vec<String> = distractors
                        .iter()
                        .map(|d| d.meaning.clone())
                        .filter(|m| m != &target.meaning)
                        .take(3)
                        .collect();
                    if opts.len() < 3 {
                        continue;
                    }
                    opts.push(target.meaning.clone());
                    opts.shuffle(&mut rng);
                    let idx = opts.iter().position(|x| x == &target.meaning).unwrap_or(0) as i32;
                    questions.push(QuizQuestion {
                        vocab_id: target.id.clone(),
                        mode: "listening".to_string(),
                        prompt: target.hiragana.clone(),
                        sub_prompt: target.kanji.clone(),
                        correct_answer: target.meaning.clone(),
                        options: opts,
                        correct_index: idx,
                        hint: target.hanviet.clone(),
                    });
                }
                _ => {
                    // "meaning"
                    let mut opts: Vec<String> = distractors
                        .iter()
                        .map(|d| d.meaning.clone())
                        .filter(|m| m != &target.meaning)
                        .take(3)
                        .collect();
                    if opts.len() < 3 {
                        continue;
                    }
                    opts.push(target.meaning.clone());
                    opts.shuffle(&mut rng);
                    let idx = opts.iter().position(|x| x == &target.meaning).unwrap_or(0) as i32;
                    questions.push(QuizQuestion {
                        vocab_id: target.id.clone(),
                        mode: "meaning".to_string(),
                        prompt: target.kanji.clone(),
                        sub_prompt: format!("{} · {}", target.hiragana, target.hanviet),
                        correct_answer: target.meaning.clone(),
                        options: opts,
                        correct_index: idx,
                        hint: target.example_jp.clone(),
                    });
                }
            }
        }
        Ok(questions)
    }

    pub fn export_sync_payload(&self) -> Result<SyncPayload, NihonGoError> {
        let device_id = self.get_device_id()?;
        let exported_at = now_unix_ms();

        let mut cards = Vec::new();
        {
            let mut stmt = self.conn.prepare(
                "SELECT vocab_id, state, stability, difficulty, elapsed_days, scheduled_days,
                        reps, lapses, due_at, last_review, is_favorite, is_mastered, updated_at
                 FROM srs_cards",
            )?;
            let rows = stmt.query_map([], map_srs_card_row)?;
            for r in rows {
                cards.push(r?);
            }
        }

        let mut review_logs = Vec::new();
        {
            let mut stmt = self.conn.prepare(
                "SELECT id, vocab_id, rating, state_before, elapsed_days, scheduled_days, reviewed_at, duration_ms
                 FROM review_logs",
            )?;
            let rows = stmt.query_map([], |r| {
                Ok(ReviewLogRecord {
                    id: r.get(0)?,
                    vocab_id: r.get(1)?,
                    rating: r.get(2)?,
                    state_before: r.get(3)?,
                    elapsed_days: r.get(4)?,
                    scheduled_days: r.get(5)?,
                    reviewed_at: r.get(6)?,
                    duration_ms: r.get(7)?,
                })
            })?;
            for r in rows {
                review_logs.push(r?);
            }
        }

        let mut settings = Vec::new();
        {
            let mut stmt = self.conn.prepare(
                "SELECT key, value, updated_at FROM app_settings WHERE key != 'device_id'",
            )?;
            let rows = stmt.query_map([], |r| {
                Ok(SettingRecord {
                    key: r.get(0)?,
                    value: r.get(1)?,
                    updated_at: r.get(2)?,
                })
            })?;
            for r in rows {
                settings.push(r?);
            }
        }

        Ok(SyncPayload {
            device_id,
            exported_at,
            cards,
            review_logs,
            settings,
        })
    }

    pub fn merge_sync_payload(&self, payload: &SyncPayload) -> Result<SyncResult, NihonGoError> {
        let tx = self.conn.unchecked_transaction()?;
        let mut cards_updated = 0i32;
        let mut logs_added = 0i32;
        let mut settings_updated = 0i32;

        for c in &payload.cards {
            let local: Option<(i64, i32)> = tx
                .query_row(
                    "SELECT updated_at, reps FROM srs_cards WHERE vocab_id = ?1",
                    params![c.vocab_id],
                    |r| Ok((r.get(0)?, r.get(1)?)),
                )
                .optional()?;

            let should_apply = match local {
                None => true,
                Some((local_ts, local_reps)) => {
                    c.updated_at > local_ts || (c.updated_at == local_ts && c.reps > local_reps)
                }
            };

            if should_apply {
                tx.execute(
                    "INSERT INTO srs_cards
                     (vocab_id, state, stability, difficulty, elapsed_days, scheduled_days, reps, lapses, due_at, last_review, is_favorite, is_mastered, updated_at)
                     VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12, ?13)
                     ON CONFLICT(vocab_id) DO UPDATE SET
                       state = excluded.state,
                       stability = excluded.stability,
                       difficulty = excluded.difficulty,
                       elapsed_days = excluded.elapsed_days,
                       scheduled_days = excluded.scheduled_days,
                       reps = excluded.reps,
                       lapses = excluded.lapses,
                       due_at = excluded.due_at,
                       last_review = excluded.last_review,
                       is_favorite = excluded.is_favorite,
                       is_mastered = excluded.is_mastered,
                       updated_at = excluded.updated_at",
                    params![
                        c.vocab_id,
                        c.state,
                        c.stability,
                        c.difficulty,
                        c.elapsed_days,
                        c.scheduled_days,
                        c.reps,
                        c.lapses,
                        c.due_at,
                        c.last_review,
                        if c.is_favorite { 1 } else { 0 },
                        if c.is_mastered { 1 } else { 0 },
                        c.updated_at,
                    ],
                )?;
                cards_updated += 1;
            }
        }

        {
            let mut log_stmt = tx.prepare(
                "INSERT OR IGNORE INTO review_logs (id, vocab_id, rating, state_before, elapsed_days, scheduled_days, reviewed_at, duration_ms)
                 VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8)",
            )?;
            for l in &payload.review_logs {
                let inserted = log_stmt.execute(params![
                    l.id,
                    l.vocab_id,
                    l.rating,
                    l.state_before,
                    l.elapsed_days,
                    l.scheduled_days,
                    l.reviewed_at,
                    l.duration_ms,
                ])?;
                logs_added += inserted as i32;
            }
        }

        for s in &payload.settings {
            if s.key == "device_id" {
                continue;
            }
            let local_ts: Option<i64> = tx
                .query_row(
                    "SELECT updated_at FROM app_settings WHERE key = ?1",
                    params![s.key],
                    |r| r.get(0),
                )
                .optional()?;
            if local_ts.map(|t| s.updated_at > t).unwrap_or(true) {
                tx.execute(
                    "INSERT INTO app_settings (key, value, updated_at) VALUES (?1, ?2, ?3)
                     ON CONFLICT(key) DO UPDATE SET value = excluded.value, updated_at = excluded.updated_at",
                    params![s.key, s.value, s.updated_at],
                )?;
                settings_updated += 1;
            }
        }

        tx.commit()?;
        Ok(SyncResult {
            peer_device_id: payload.device_id.clone(),
            cards_merged: payload.cards.len() as i32,
            cards_updated,
            logs_added,
            settings_updated,
        })
    }
}

fn append_filters(sql: &mut String, lesson_filter: i32, status_filter: i32, now: i64) {
    if lesson_filter != -1 {
        sql.push_str(&format!(" AND v.lesson = {} ", lesson_filter));
    }
    match status_filter {
        1 => sql.push_str(" AND COALESCE(s.is_favorite, 0) = 1 "),
        2 => sql.push_str(&format!(
            " AND COALESCE(s.state, 0) != 0 AND COALESCE(s.due_at, 0) <= {} ",
            now
        )),
        3 => sql.push_str(" AND COALESCE(s.is_mastered, 0) = 1 "),
        4 => sql.push_str(" AND COALESCE(s.state, 0) = 0 "),
        _ => {}
    }
}

fn build_fts_query(q_norm: &str, q_romaji: &str) -> String {
    let mut terms: Vec<String> = Vec::new();
    for raw in q_norm.split_whitespace() {
        let clean: String = raw.chars().filter(|c| c.is_alphanumeric()).collect();
        if !clean.is_empty() {
            terms.push(format!("{}*", clean));
        }
    }
    if !q_romaji.is_empty() && q_romaji != q_norm && q_romaji.is_ascii() {
        return format!("({}) OR ({}*)", terms.join(" "), q_romaji);
    }
    terms.join(" ")
}

fn map_vocab_row(r: &rusqlite::Row<'_>) -> rusqlite::Result<VocabEntry> {
    Ok(VocabEntry {
        id: r.get(0)?,
        lesson: r.get(1)?,
        lesson_title: r.get(2)?,
        kanji: r.get(3)?,
        hiragana: r.get(4)?,
        romaji: r.get(5)?,
        hanviet: r.get(6)?,
        meaning: r.get(7)?,
        word_type: r.get(8)?,
        level: r.get(9)?,
        example_jp: r.get(10)?,
        example_romaji: r.get(11)?,
        example_vi: r.get(12)?,
        note: r.get(13)?,
        pitch_accent: r.get(14)?,
        is_favorite: r.get::<_, i32>(15)? != 0,
        is_mastered: r.get::<_, i32>(16)? != 0,
        srs_state: CardState::from_i32(r.get(17)?),
        due_at: r.get(18)?,
        reps: r.get(19)?,
        lapses: r.get(20)?,
        stability: r.get(21)?,
        difficulty: r.get(22)?,
    })
}

fn map_srs_card_row(r: &rusqlite::Row<'_>) -> rusqlite::Result<SrsCardRecord> {
    Ok(SrsCardRecord {
        vocab_id: r.get(0)?,
        state: r.get(1)?,
        stability: r.get(2)?,
        difficulty: r.get(3)?,
        elapsed_days: r.get(4)?,
        scheduled_days: r.get(5)?,
        reps: r.get(6)?,
        lapses: r.get(7)?,
        due_at: r.get(8)?,
        last_review: r.get(9)?,
        is_favorite: r.get::<_, i32>(10)? != 0,
        is_mastered: r.get::<_, i32>(11)? != 0,
        updated_at: r.get(12)?,
    })
}

fn map_kanji_row(r: &rusqlite::Row<'_>) -> rusqlite::Result<KanjiEntry> {
    let strokes_json: String = r.get(9)?;
    let strokes_svg: Vec<String> = serde_json::from_str(&strokes_json).unwrap_or_default();
    Ok(KanjiEntry {
        kanji: r.get(0)?,
        soumatome_index: r.get(1)?,
        soumatome_page: r.get(2)?,
        hanviet: r.get(3)?,
        onyomi: r.get(4)?,
        kunyomi: r.get(5)?,
        meaning_vi: r.get(6)?,
        stroke_count: r.get(7)?,
        radical: r.get(8)?,
        strokes_svg,
        level: r.get(10)?,
    })
}
