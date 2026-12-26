use crate::error::KotoJpError;
use crate::fsrs;
use crate::japanese::{
    katakana_to_hiragana, normalize_romaji, parse_furigana, strip_vietnamese_diacritics,
};
use crate::models::{
    BackupImportResult, CardState, CustomVocabRecord, DailyStat, DashboardStats, LessonSummary,
    QuizQuestion, ReviewRating, SchedulePreview, SrsCardRecord, UserNoteRecord, VocabEntry,
};
use rand::seq::SliceRandom;
use rand::thread_rng;
use rusqlite::{params, Connection, OptionalExtension};
use serde::{Deserialize, Serialize};
use std::collections::{HashMap, HashSet};
use std::time::{SystemTime, UNIX_EPOCH};

/// Minimum lapse count before a word is flagged as a leech ("từ hay quên").
pub const LEECH_MIN_LAPSES: i32 = 3;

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
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
struct LegacyUserProgress {
    #[serde(default)]
    favorites: Vec<String>,
    #[serde(default)]
    mastered: Vec<String>,
}

/// Internal `.kotojp` JSON format (compatible with v2.x backups).
#[derive(Debug, Clone, Serialize, Deserialize)]
struct BackupReviewLog {
    id: String,
    vocab_id: String,
    rating: i32,
    state_before: i32,
    elapsed_days: i32,
    scheduled_days: i32,
    reviewed_at: i64,
    duration_ms: i64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
struct BackupSetting {
    key: String,
    value: String,
    updated_at: i64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
struct BackupPayload {
    #[serde(default)]
    device_id: String,
    #[serde(default)]
    exported_at: i64,
    #[serde(default)]
    cards: Vec<SrsCardRecord>,
    #[serde(default)]
    review_logs: Vec<BackupReviewLog>,
    #[serde(default)]
    settings: Vec<BackupSetting>,
    #[serde(default)]
    custom_vocab: Vec<CustomVocabRecord>,
    #[serde(default)]
    user_notes: Vec<UserNoteRecord>,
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

#[derive(Debug, Clone)]
struct UndoEntry {
    vocab_id: String,
    prev_card: Option<SrsCardRecord>,
    log_id: String,
}

const MAX_UNDO_STACK: usize = 50;

pub struct Database {
    pub(crate) conn: Connection,
    undo_stack: Vec<UndoEntry>,
}

impl Database {
    pub fn open(path: &str) -> Result<Self, KotoJpError> {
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
        let db = Self {
            conn,
            undo_stack: Vec::new(),
        };
        db.init_schema()?;
        Ok(db)
    }

    fn init_schema(&self) -> Result<(), KotoJpError> {
        self.conn.execute_batch(
            "
            PRAGMA busy_timeout = 5000;
            PRAGMA journal_mode = WAL;
            PRAGMA synchronous = NORMAL;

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
                note TEXT NOT NULL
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
                updated_at INTEGER NOT NULL DEFAULT 0,
                favorite_updated_at INTEGER NOT NULL DEFAULT 0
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

        self.init_ext_schema()?;
        self.ensure_srs_columns()?;
        self.ensure_device_id()?;
        Ok(())
    }

    fn ensure_srs_columns(&self) -> Result<(), KotoJpError> {
        let mut has_fav_ts = false;
        {
            let mut stmt = self.conn.prepare("PRAGMA table_info(srs_cards)")?;
            let rows = stmt.query_map([], |r| r.get::<_, String>(1))?;
            for r in rows {
                if r? == "favorite_updated_at" {
                    has_fav_ts = true;
                    break;
                }
            }
        }
        if !has_fav_ts {
            self.conn.execute(
                "ALTER TABLE srs_cards ADD COLUMN favorite_updated_at INTEGER NOT NULL DEFAULT 0",
                [],
            )?;
        }
        Ok(())
    }

    fn ensure_device_id(&self) -> Result<String, KotoJpError> {
        if let Some(id) = self.get_setting("device_id")? {
            return Ok(id);
        }
        let id = format!("dev_{:x}_{:x}", now_unix_ms(), rand::random::<u32>());
        self.set_setting("device_id", &id)?;
        Ok(id)
    }

    pub fn get_device_id(&self) -> Result<String, KotoJpError> {
        self.ensure_device_id()
    }

    pub fn get_setting(&self, key: &str) -> Result<Option<String>, KotoJpError> {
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

    pub fn set_setting(&self, key: &str, value: &str) -> Result<(), KotoJpError> {
        let now = now_unix_ms();
        self.conn.execute(
            "INSERT INTO app_settings (key, value, updated_at) VALUES (?1, ?2, ?3)
             ON CONFLICT(key) DO UPDATE SET value = excluded.value, updated_at = excluded.updated_at",
            params![key, value, now],
        )?;
        Ok(())
    }

    pub fn import_vocab_json(&self, json_str: &str) -> Result<i32, KotoJpError> {
        let clean = json_str.trim_start_matches('\u{FEFF}');
        let items: Vec<RawVocab> = serde_json::from_str(clean)?;
        let incoming_ids: HashSet<&str> = items.iter().map(|i| i.id.as_str()).collect();

        let tx = self.conn.unchecked_transaction()?;
        {
            // Remove canonical vocab entries (lesson > 0) no longer present, preserving custom mined words (lesson = 0)
            let existing_ids: Vec<String> = {
                let mut stmt = tx.prepare("SELECT id FROM vocab WHERE lesson > 0")?;
                let rows = stmt.query_map([], |r| r.get(0))?;
                let mut ids = Vec::new();
                for r in rows {
                    ids.push(r?);
                }
                ids
            };
            {
                let mut del_stmt = tx.prepare("DELETE FROM vocab WHERE id = ?1")?;
                for eid in existing_ids {
                    if !incoming_ids.contains(eid.as_str()) {
                        del_stmt.execute(params![eid])?;
                    }
                }
            }

            tx.execute("DELETE FROM vocab_fts", [])?;
            let mut stmt = tx.prepare(
                "INSERT OR REPLACE INTO vocab
                 (id, lesson, lesson_title, kanji, hiragana, romaji, romaji_norm, hanviet, hanviet_norm,
                  meaning, meaning_norm, word_type, level, example_jp, example_romaji, example_vi, note)
                 VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12, ?13, ?14, ?15, ?16, ?17)",
            )?;
            let mut fts_stmt = tx.prepare(
                "INSERT INTO vocab_fts (id, kanji, hiragana, romaji_norm, hanviet_norm, meaning_norm, example_jp, note)
                 VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8)",
            )?;
            let mut srs_stmt = tx.prepare(
                "INSERT OR IGNORE INTO srs_cards
                 (vocab_id, state, stability, difficulty, elapsed_days, scheduled_days, reps, lapses, due_at, last_review, is_favorite, is_mastered, updated_at)
                 VALUES (?1, 0, 0.0, 0.0, 0, 0, 0, 0, 0, 0, 0, 0, 0)",
            )?;

            for item in &items {
                let romaji_norm = normalize_romaji(&item.romaji);
                let hanviet_norm = strip_vietnamese_diacritics(&item.hanviet);
                let meaning_norm = strip_vietnamese_diacritics(&item.meaning);
                let hira_folded = katakana_to_hiragana(&item.hiragana);
                let ex_vi_norm = strip_vietnamese_diacritics(&item.example_vi);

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
                ])?;
                fts_stmt.execute(params![
                    item.id,
                    item.kanji,
                    hira_folded,
                    format!("{} {}", item.romaji, romaji_norm),
                    hanviet_norm,
                    format!("{} {}", meaning_norm, ex_vi_norm),
                    item.example_jp,
                    strip_vietnamese_diacritics(&item.note),
                ])?;
                srs_stmt.execute(params![item.id])?;
            }
        }
        tx.commit()?;
        Ok(items.len() as i32)
    }

    pub fn import_legacy_progress_json(&self, json_str: &str) -> Result<i32, KotoJpError> {
        let clean = json_str.trim_start_matches('\u{FEFF}');
        let prog: LegacyUserProgress = serde_json::from_str(clean)?;
        let now_s = now_unix_sec();
        let now_m = now_unix_ms();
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
                 VALUES (?1, 2, 21.0, 5.0, 21, 1, ?2, ?3, 1, ?4)
                 ON CONFLICT(vocab_id) DO UPDATE SET
                    is_mastered = 1,
                    state = CASE WHEN srs_cards.state = 0 THEN 2 ELSE srs_cards.state END,
                    stability = CASE WHEN srs_cards.stability <= 0.0 THEN 21.0 ELSE srs_cards.stability END,
                    difficulty = CASE WHEN srs_cards.difficulty <= 0.0 THEN 5.0 ELSE srs_cards.difficulty END,
                    scheduled_days = CASE WHEN srs_cards.scheduled_days = 0 THEN 21 ELSE srs_cards.scheduled_days END,
                    reps = CASE WHEN srs_cards.reps = 0 THEN 1 ELSE srs_cards.reps END,
                    last_review = CASE WHEN srs_cards.last_review = 0 THEN excluded.last_review ELSE srs_cards.last_review END,
                    due_at = CASE WHEN srs_cards.due_at = 0 THEN excluded.due_at ELSE srs_cards.due_at END,
                    updated_at = MAX(srs_cards.updated_at, excluded.updated_at)",
                params![vid, now_s + 21 * 86_400, now_s, now_m],
            )?;
            updated += n as i32;
        }
        tx.commit()?;
        Ok(updated)
    }

    pub fn vocab_count(&self) -> Result<i32, KotoJpError> {
        let c: i32 = self
            .conn
            .query_row("SELECT COUNT(*) FROM vocab", [], |r| r.get(0))?;
        Ok(c)
    }

    /// Search vocabulary with Katakana/Hiragana folding, escaped LIKE wildcards,
    /// `example_vi` coverage, and deterministic relevance ranking.
    /// `lesson_filter`: `-1` for all.
    /// `status_filter`: `0=All, 1=Favorite, 2=Due, 3=Mastered, 4=Unlearned`.
    pub fn search_vocab(
        &self,
        query: &str,
        lesson_filter: i32,
        status_filter: i32,
        limit: i32,
    ) -> Result<Vec<VocabEntry>, KotoJpError> {
        let q = query.trim();
        let now = now_unix_sec();
        let max_rows = limit.clamp(1, 1000);

        if q.is_empty() {
            let mut sql = String::from(
                "SELECT v.id, v.lesson, v.lesson_title, v.kanji, v.hiragana, v.romaji, v.hanviet,
                        v.meaning, v.word_type, v.level, v.example_jp, v.example_romaji, v.example_vi,
                        v.note,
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

        let q_hira = katakana_to_hiragana(q);
        let q_norm = strip_vietnamese_diacritics(q);
        let q_romaji = normalize_romaji(&q_norm);
        let fts_query = build_fts_query(&q_norm, &q_romaji);

        let mut seen = HashSet::new();
        let mut results: Vec<VocabEntry> = Vec::new();

        // 1. Substring / exact / prefix scan with escaped LIKE wildcards for accurate ranking
        let escaped_raw = escape_like(q);
        let escaped_hira = escape_like(&q_hira);
        let escaped_norm = escape_like(&q_norm);
        let escaped_romaji = if q_romaji.is_empty() {
            escaped_norm.clone()
        } else {
            escape_like(&q_romaji)
        };

        let like_raw = format!("%{}%", escaped_raw);
        let like_hira = format!("%{}%", escaped_hira);
        let like_norm = format!("%{}%", escaped_norm);
        let like_romaji = format!("%{}%", escaped_romaji);
        let prefix_raw = format!("{}%", escaped_raw);
        let prefix_hira = format!("{}%", escaped_hira);
        let prefix_norm = format!("{}%", escaped_norm);
        let prefix_romaji = format!("{}%", escaped_romaji);

        let mut sql = String::from(
            "SELECT v.id, v.lesson, v.lesson_title, v.kanji, v.hiragana, v.romaji, v.hanviet,
                    v.meaning, v.word_type, v.level, v.example_jp, v.example_romaji, v.example_vi,
                    v.note,
                    COALESCE(s.is_favorite, 0), COALESCE(s.is_mastered, 0), COALESCE(s.state, 0),
                    COALESCE(s.due_at, 0), COALESCE(s.reps, 0), COALESCE(s.lapses, 0),
                    COALESCE(s.stability, 0.0), COALESCE(s.difficulty, 0.0)
             FROM vocab v
             LEFT JOIN srs_cards s ON v.id = s.vocab_id
             WHERE (
                v.kanji LIKE ?1 ESCAPE '\\'
                OR v.hiragana LIKE ?2 ESCAPE '\\'
                OR v.romaji_norm LIKE ?4 ESCAPE '\\'
                OR v.hanviet_norm LIKE ?3 ESCAPE '\\'
                OR v.meaning_norm LIKE ?3 ESCAPE '\\'
                OR v.example_jp LIKE ?1 ESCAPE '\\'
                OR v.example_vi LIKE ?1 ESCAPE '\\'
                OR v.note LIKE ?1 ESCAPE '\\'
             ) ",
        );
        append_filters(&mut sql, lesson_filter, status_filter, now);
        sql.push_str(
            " ORDER BY
                CASE
                  WHEN v.kanji = ?5 OR v.hiragana = ?6 OR v.romaji_norm = ?7 THEN 0
                  WHEN v.kanji LIKE ?8 ESCAPE '\\' OR v.hiragana LIKE ?9 ESCAPE '\\' THEN 1
                  WHEN v.romaji_norm LIKE ?10 ESCAPE '\\' OR v.hanviet_norm LIKE ?11 ESCAPE '\\' THEN 2
                  WHEN v.meaning_norm LIKE ?3 ESCAPE '\\' THEN 3
                  ELSE 4
                END ASC,
                v.lesson ASC,
                v.id ASC
              LIMIT ?12",
        );

        {
            let mut stmt = self.conn.prepare(&sql)?;
            let rows = stmt.query_map(
                params![
                    like_raw,
                    like_hira,
                    like_norm,
                    like_romaji,
                    q,
                    q_hira,
                    q_romaji,
                    prefix_raw,
                    prefix_hira,
                    prefix_romaji,
                    prefix_norm,
                    max_rows
                ],
                map_vocab_row,
            )?;
            for r in rows {
                let item = r?;
                if seen.insert(item.id.clone()) {
                    results.push(item);
                }
            }
        }

        // 2. Supplement with FTS5 multi-token prefix search if room remains (e.g. non-contiguous Vietnamese words)
        if (results.len() as i32) < max_rows && !fts_query.is_empty() {
            let mut fts_sql = String::from(
                "SELECT v.id, v.lesson, v.lesson_title, v.kanji, v.hiragana, v.romaji, v.hanviet,
                        v.meaning, v.word_type, v.level, v.example_jp, v.example_romaji, v.example_vi,
                        v.note,
                        COALESCE(s.is_favorite, 0), COALESCE(s.is_mastered, 0), COALESCE(s.state, 0),
                        COALESCE(s.due_at, 0), COALESCE(s.reps, 0), COALESCE(s.lapses, 0),
                        COALESCE(s.stability, 0.0), COALESCE(s.difficulty, 0.0)
                 FROM vocab_fts f
                 JOIN vocab v ON v.id = f.id
                 LEFT JOIN srs_cards s ON v.id = s.vocab_id
                 WHERE vocab_fts MATCH ?1 ",
            );
            append_filters(&mut fts_sql, lesson_filter, status_filter, now);
            fts_sql.push_str(
                " ORDER BY bm25(vocab_fts, 0.0, 10.0, 8.0, 6.0, 5.0, 4.0, 1.0, 0.5) LIMIT ?2",
            );

            if let Ok(mut stmt) = self.conn.prepare(&fts_sql) {
                if let Ok(rows) = stmt.query_map(params![fts_query, max_rows], map_vocab_row) {
                    for r in rows.flatten() {
                        if seen.insert(r.id.clone()) {
                            results.push(r);
                            if results.len() as i32 >= max_rows {
                                break;
                            }
                        }
                    }
                }
            }
        }

        // Also handle Vietnamese accent-stripped substring hits on `example_vi` / `note` via FTS fallback above.
        Ok(results)
    }

    pub fn get_vocab_by_id(&self, vocab_id: &str) -> Result<Option<VocabEntry>, KotoJpError> {
        let mut stmt = self.conn.prepare(
            "SELECT v.id, v.lesson, v.lesson_title, v.kanji, v.hiragana, v.romaji, v.hanviet,
                    v.meaning, v.word_type, v.level, v.example_jp, v.example_romaji, v.example_vi,
                    v.note,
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

    pub fn toggle_favorite(&self, vocab_id: &str) -> Result<bool, KotoJpError> {
        let now_m = now_unix_ms();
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
            "INSERT INTO srs_cards (vocab_id, is_favorite, updated_at, favorite_updated_at) VALUES (?1, ?2, 0, ?3)
             ON CONFLICT(vocab_id) DO UPDATE SET is_favorite = excluded.is_favorite, favorite_updated_at = excluded.favorite_updated_at",
            params![vocab_id, next, now_m],
        )?;
        Ok(next == 1)
    }

    pub fn toggle_mastered(&self, vocab_id: &str) -> Result<bool, KotoJpError> {
        let now_s = now_unix_sec();
        let now_m = now_unix_ms();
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
                 VALUES (?1, 2, 21.0, 5.0, 21, 1, ?2, ?3, 1, ?4)
                 ON CONFLICT(vocab_id) DO UPDATE SET
                    is_mastered = 1,
                    state = 2,
                    stability = CASE WHEN srs_cards.stability < 21.0 THEN 21.0 ELSE srs_cards.stability END,
                    difficulty = CASE WHEN srs_cards.difficulty <= 0.0 THEN 5.0 ELSE srs_cards.difficulty END,
                    scheduled_days = CASE WHEN srs_cards.scheduled_days < 21 THEN 21 ELSE srs_cards.scheduled_days END,
                    reps = CASE WHEN srs_cards.reps < 1 THEN 1 ELSE srs_cards.reps END,
                    last_review = ?3,
                    due_at = CASE WHEN srs_cards.due_at < ?2 THEN ?2 ELSE srs_cards.due_at END,
                    updated_at = ?4",
                params![vocab_id, now_s + 21 * 86_400, now_s, now_m],
            )?;
        } else {
            self.conn.execute(
                "INSERT INTO srs_cards (vocab_id, state, due_at, is_mastered, updated_at)
                 VALUES (?1, 0, 0, 0, ?2)
                 ON CONFLICT(vocab_id) DO UPDATE SET
                    is_mastered = 0,
                    state = 0,
                    due_at = 0,
                    updated_at = ?2",
                params![vocab_id, now_m],
            )?;
        }
        Ok(next == 1)
    }

    fn get_existing_card(&self, vocab_id: &str) -> Result<Option<SrsCardRecord>, KotoJpError> {
        Ok(self
            .conn
            .query_row(
                "SELECT vocab_id, state, stability, difficulty, elapsed_days, scheduled_days,
                        reps, lapses, due_at, last_review, is_favorite, is_mastered, updated_at,
                        favorite_updated_at
                 FROM srs_cards WHERE vocab_id = ?1",
                params![vocab_id],
                map_srs_card_row,
            )
            .optional()?)
    }

    fn get_or_default_card(&self, vocab_id: &str) -> Result<SrsCardRecord, KotoJpError> {
        Ok(self.get_existing_card(vocab_id)?.unwrap_or(SrsCardRecord {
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
            favorite_updated_at: 0,
        }))
    }

    pub fn preview_card_schedule(
        &self,
        vocab_id: &str,
        now_sec: Option<i64>,
    ) -> Result<SchedulePreview, KotoJpError> {
        let card = self.get_or_default_card(vocab_id)?;
        let now = now_sec.unwrap_or_else(now_unix_sec);
        let retention = self.get_fsrs_retention();
        Ok(fsrs::preview_schedule_with_retention(&card, now, retention))
    }

    pub fn submit_review(
        &mut self,
        vocab_id: &str,
        rating: ReviewRating,
        duration_ms: i64,
        now_sec: Option<i64>,
    ) -> Result<SrsCardRecord, KotoJpError> {
        self.submit_review_with_mode(vocab_id, rating, duration_ms, now_sec, true)
    }

    /// Record a quiz response into daily goal, streak, heatmap, and SRS schedule
    /// without pushing onto the flashcard undo stack.
    pub fn submit_quiz_answer(
        &mut self,
        vocab_id: &str,
        is_correct: bool,
        duration_ms: i64,
        now_sec: Option<i64>,
    ) -> Result<SrsCardRecord, KotoJpError> {
        let rating = if is_correct {
            ReviewRating::Good
        } else {
            ReviewRating::Again
        };
        self.submit_review_with_mode(vocab_id, rating, duration_ms, now_sec, false)
    }

    pub fn can_undo_review(&self) -> bool {
        !self.undo_stack.is_empty()
    }

    pub fn clear_review_undo(&mut self) {
        self.undo_stack.clear();
    }

    /// Revert the most recent flashcard review, deleting its log row and restoring
    /// the prior SRS state while preserving any subsequent favorite toggle.
    pub fn undo_last_review(&mut self) -> Result<Option<String>, KotoJpError> {
        let Some(entry) = self.undo_stack.pop() else {
            return Ok(None);
        };

        let tx = self.conn.unchecked_transaction()?;
        tx.execute(
            "DELETE FROM review_logs WHERE id = ?1",
            params![entry.log_id],
        )?;

        let (cur_fav, cur_fav_ts): (i32, i64) = tx
            .query_row(
                "SELECT COALESCE(is_favorite, 0), COALESCE(favorite_updated_at, 0)
                 FROM srs_cards WHERE vocab_id = ?1",
                params![entry.vocab_id],
                |r| Ok((r.get(0)?, r.get(1)?)),
            )
            .optional()?
            .unwrap_or((0, 0));

        match entry.prev_card {
            Some(prev) => {
                tx.execute(
                    "INSERT INTO srs_cards
                     (vocab_id, state, stability, difficulty, elapsed_days, scheduled_days, reps, lapses, due_at, last_review, is_favorite, is_mastered, updated_at, favorite_updated_at)
                     VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12, ?13, ?14)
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
                       updated_at = excluded.updated_at,
                       favorite_updated_at = excluded.favorite_updated_at",
                    params![
                        prev.vocab_id,
                        prev.state,
                        prev.stability,
                        prev.difficulty,
                        prev.elapsed_days,
                        prev.scheduled_days,
                        prev.reps,
                        prev.lapses,
                        prev.due_at,
                        prev.last_review,
                        cur_fav,
                        if prev.is_mastered { 1 } else { 0 },
                        prev.updated_at,
                        cur_fav_ts,
                    ],
                )?;
            }
            None => {
                tx.execute(
                    "UPDATE srs_cards SET
                       state = 0,
                       stability = 0.0,
                       difficulty = 0.0,
                       elapsed_days = 0,
                       scheduled_days = 0,
                       reps = 0,
                       lapses = 0,
                       due_at = 0,
                       last_review = 0,
                       is_mastered = 0,
                       updated_at = 0,
                       is_favorite = ?2,
                       favorite_updated_at = ?3
                     WHERE vocab_id = ?1",
                    params![entry.vocab_id, cur_fav, cur_fav_ts],
                )?;
            }
        }
        tx.commit()?;
        Ok(Some(entry.vocab_id))
    }

    fn submit_review_with_mode(
        &mut self,
        vocab_id: &str,
        rating: ReviewRating,
        duration_ms: i64,
        now_sec: Option<i64>,
        record_undo: bool,
    ) -> Result<SrsCardRecord, KotoJpError> {
        let now_s = now_sec.unwrap_or_else(now_unix_sec);
        let now_m = match now_sec {
            Some(s) => s.saturating_mul(1000),
            None => now_unix_ms(),
        };
        let prev_card = self.get_existing_card(vocab_id)?;
        let cur = prev_card.clone().unwrap_or(SrsCardRecord {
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
            favorite_updated_at: 0,
        });
        let retention = self.get_fsrs_retention();
        let next = fsrs::schedule_review_with_retention(&cur, rating, now_s, now_m, retention);
        let device_id = self.get_device_id()?;
        let log_id = format!("{}_{}_{:x}", device_id, now_m, rand::random::<u32>());

        let tx = self.conn.unchecked_transaction()?;
        tx.execute(
            "INSERT INTO srs_cards
             (vocab_id, state, stability, difficulty, elapsed_days, scheduled_days, reps, lapses, due_at, last_review, is_favorite, is_mastered, updated_at, favorite_updated_at)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12, ?13, ?14)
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
                next.favorite_updated_at,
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
                now_s,
                duration_ms.max(0),
            ],
        )?;
        tx.commit()?;

        if record_undo {
            if self.undo_stack.len() >= MAX_UNDO_STACK {
                self.undo_stack.remove(0);
            }
            self.undo_stack.push(UndoEntry {
                vocab_id: vocab_id.to_string(),
                prev_card,
                log_id,
            });
        }
        Ok(next)
    }

    pub fn get_due_cards(
        &self,
        lesson_filter: i32,
        new_limit: i32,
        total_limit: i32,
        now_sec: Option<i64>,
    ) -> Result<Vec<VocabEntry>, KotoJpError> {
        let now = now_sec.unwrap_or_else(now_unix_sec);
        let safe_total = total_limit.clamp(0, 1000);
        let safe_new = new_limit.clamp(0, 1000);
        if safe_total == 0 {
            return Ok(vec![]);
        }

        let mut out = Vec::new();
        let mut seen = HashSet::new();

        // 1. Due Learning/Review/Relearning cards first
        let mut sql_due = String::from(
            "SELECT v.id, v.lesson, v.lesson_title, v.kanji, v.hiragana, v.romaji, v.hanviet,
                    v.meaning, v.word_type, v.level, v.example_jp, v.example_romaji, v.example_vi,
                    v.note,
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
            let rows = stmt.query_map(params![now, safe_total], map_vocab_row)?;
            for r in rows {
                let item = r?;
                if seen.insert(item.id.clone()) {
                    out.push(item);
                }
            }
        }

        // 2. Fill remaining quota with New cards
        let remaining = (safe_total - out.len() as i32).min(safe_new);
        if remaining > 0 {
            let mut sql_new = String::from(
                "SELECT v.id, v.lesson, v.lesson_title, v.kanji, v.hiragana, v.romaji, v.hanviet,
                        v.meaning, v.word_type, v.level, v.example_jp, v.example_romaji, v.example_vi,
                        v.note,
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

    /// Return cards from a specific lesson ordered by due/unmastered first so users can
    /// freely practice any lesson even when `due == 0`.
    pub fn get_lesson_practice_cards(
        &self,
        lesson: i32,
        limit: i32,
        now_sec: Option<i64>,
    ) -> Result<Vec<VocabEntry>, KotoJpError> {
        let now = now_sec.unwrap_or_else(now_unix_sec);
        let max_rows = limit.clamp(1, 200);
        let mut stmt = self.conn.prepare(
            "SELECT v.id, v.lesson, v.lesson_title, v.kanji, v.hiragana, v.romaji, v.hanviet,
                    v.meaning, v.word_type, v.level, v.example_jp, v.example_romaji, v.example_vi,
                    v.note,
                    COALESCE(s.is_favorite, 0), COALESCE(s.is_mastered, 0), COALESCE(s.state, 0),
                    COALESCE(s.due_at, 0), COALESCE(s.reps, 0), COALESCE(s.lapses, 0),
                    COALESCE(s.stability, 0.0), COALESCE(s.difficulty, 0.0)
             FROM vocab v
             LEFT JOIN srs_cards s ON v.id = s.vocab_id
             WHERE v.lesson = ?1
             ORDER BY
               CASE
                 WHEN COALESCE(s.state, 0) != 0 AND COALESCE(s.due_at, 0) <= ?2 THEN 0
                 WHEN COALESCE(s.state, 0) = 0 THEN 1
                 WHEN COALESCE(s.is_mastered, 0) = 0 THEN 2
                 ELSE 3
               END ASC,
               COALESCE(s.due_at, 0) ASC,
               v.id ASC
             LIMIT ?3",
        )?;
        let rows = stmt.query_map(params![lesson, now, max_rows], map_vocab_row)?;
        let mut out = Vec::new();
        for r in rows {
            out.push(r?);
        }
        Ok(out)
    }

    pub fn get_lesson_summaries(
        &self,
        now_sec: Option<i64>,
    ) -> Result<Vec<LessonSummary>, KotoJpError> {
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
             WHERE v.lesson > 0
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

    pub fn get_leech_words(&self, limit: i32) -> Result<Vec<VocabEntry>, KotoJpError> {
        let max_rows = limit.clamp(1, 200);
        let mut stmt = self.conn.prepare(
            "SELECT v.id, v.lesson, v.lesson_title, v.kanji, v.hiragana, v.romaji, v.hanviet,
                    v.meaning, v.word_type, v.level, v.example_jp, v.example_romaji, v.example_vi,
                    v.note,
                    s.is_favorite, s.is_mastered, s.state, s.due_at, s.reps, s.lapses,
                    s.stability, s.difficulty
             FROM vocab v
             JOIN srs_cards s ON v.id = s.vocab_id
             WHERE s.lapses >= ?1
             ORDER BY s.lapses DESC, s.difficulty DESC
             LIMIT ?2",
        )?;
        let rows = stmt.query_map(params![LEECH_MIN_LAPSES, max_rows], map_vocab_row)?;
        let mut out = Vec::new();
        for r in rows {
            out.push(r?);
        }
        Ok(out)
    }

    pub fn get_dashboard_stats(&self, now_sec: Option<i64>) -> Result<DashboardStats, KotoJpError> {
        let now = now_sec.unwrap_or_else(now_unix_sec);
        let total_vocab = self.vocab_count()?;
        let total_lessons: i32 = self.conn.query_row(
            "SELECT COUNT(DISTINCT lesson) FROM vocab WHERE lesson > 0",
            [],
            |r| r.get(0),
        )?;

        // JOIN vocab on every count so orphan srs_cards rows never inflate stats.
        let due_count: i32 = self.conn.query_row(
            "SELECT COUNT(*) FROM vocab v JOIN srs_cards s ON v.id = s.vocab_id WHERE s.state != 0 AND s.due_at <= ?1",
            params![now],
            |r| r.get(0),
        )?;
        let new_count: i32 = self.conn.query_row(
            "SELECT COUNT(*) FROM vocab v LEFT JOIN srs_cards s ON v.id = s.vocab_id WHERE COALESCE(s.state, 0) = 0",
            [],
            |r| r.get(0),
        )?;
        let mastered_count: i32 = self.conn.query_row(
            "SELECT COUNT(*) FROM vocab v JOIN srs_cards s ON v.id = s.vocab_id WHERE s.is_mastered = 1",
            [],
            |r| r.get(0),
        )?;
        let favorite_count: i32 = self.conn.query_row(
            "SELECT COUNT(*) FROM vocab v JOIN srs_cards s ON v.id = s.vocab_id WHERE s.is_favorite = 1",
            [],
            |r| r.get(0),
        )?;
        let leech_count: i32 = self.conn.query_row(
            "SELECT COUNT(*) FROM vocab v JOIN srs_cards s ON v.id = s.vocab_id WHERE s.lapses >= ?1",
            params![LEECH_MIN_LAPSES],
            |r| r.get(0),
        )?;

        // Fetch ALL review day counts in a single grouped query (unlimited accurate streak!).
        let mut day_counts: HashMap<String, i32> = HashMap::new();
        {
            let mut stmt = self.conn.prepare(
                "SELECT date(reviewed_at, 'unixepoch', 'localtime') AS d, COUNT(*)
                 FROM review_logs
                 GROUP BY d",
            )?;
            let rows = stmt.query_map([], |r| Ok((r.get::<_, String>(0)?, r.get::<_, i32>(1)?)))?;
            for r in rows {
                let (d, c) = r?;
                day_counts.insert(d, c);
            }
        }

        // Compute consecutive calendar dates cleanly via SQLite's calendar math in one query.
        let today_str: String = self.conn.query_row(
            "SELECT date(?1, 'unixepoch', 'localtime')",
            params![now],
            |r| r.get(0),
        )?;
        let reviewed_today = *day_counts.get(&today_str).unwrap_or(&0);

        let mut heatmap_30d = Vec::with_capacity(30);
        {
            let mut stmt = self.conn.prepare(
                "WITH RECURSIVE dates(d, idx) AS (
                    SELECT date(?1, '-29 days'), 0
                    UNION ALL
                    SELECT date(d, '+1 day'), idx + 1 FROM dates WHERE idx < 29
                 )
                 SELECT d FROM dates ORDER BY idx ASC",
            )?;
            let rows = stmt.query_map(params![today_str], |r| r.get::<_, String>(0))?;
            for r in rows {
                let d_str = r?;
                let cnt = *day_counts.get(&d_str).unwrap_or(&0);
                heatmap_30d.push(DailyStat {
                    date: d_str,
                    count: cnt,
                });
            }
        }

        // Compute unlimited consecutive streak in pure Rust O(N) (zero N+1 SQL queries!).
        let mut streak = 0i32;
        if let Some(today_day) = parse_ymd_to_days(&today_str) {
            let mut active_days: Vec<i64> = day_counts
                .iter()
                .filter(|(_, &c)| c > 0)
                .filter_map(|(d, _)| parse_ymd_to_days(d))
                .collect();
            active_days.sort_unstable_by(|a, b| b.cmp(a));
            if let Some(&latest) = active_days.first() {
                if latest == today_day || latest == today_day - 1 {
                    streak = 1;
                    let mut prev = latest;
                    for &cur in active_days.iter().skip(1) {
                        if prev - cur == 1 {
                            streak += 1;
                            prev = cur;
                        } else if cur < prev {
                            break;
                        }
                    }
                }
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
            0.0
        };

        Ok(DashboardStats {
            total_vocab,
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

    pub fn generate_quiz(
        &self,
        lesson_filter: i32,
        mode: &str,
        count: i32,
    ) -> Result<Vec<QuizQuestion>, KotoJpError> {
        let pool = self.search_vocab("", lesson_filter, 0, 1000)?;
        let all_pool = if pool.len() < 4 {
            self.search_vocab("", -1, 0, 1000)?
        } else {
            pool.clone()
        };
        if pool.is_empty() || all_pool.len() < 4 {
            return Ok(vec![]);
        }

        let mut rng = thread_rng();
        let mut candidates = pool.clone();
        candidates.shuffle(&mut rng);
        let want = count.clamp(1, 50) as usize;

        let mut questions = Vec::new();
        for target in candidates {
            if questions.len() >= want {
                break;
            }
            let mut distractors: Vec<&VocabEntry> =
                all_pool.iter().filter(|v| v.id != target.id).collect();
            distractors.shuffle(&mut rng);

            match mode {
                "reading" => {
                    let opts = build_unique_options(
                        &target.hiragana,
                        distractors.iter().map(|d| d.hiragana.as_str()),
                        &mut rng,
                    );
                    let Some(opts) = opts else { continue };
                    let idx = opts.iter().position(|x| x == &target.hiragana).unwrap_or(0) as i32;
                    questions.push(QuizQuestion {
                        vocab_id: target.id.clone(),
                        mode: "reading".to_string(),
                        prompt: target.kanji.clone(),
                        sub_prompt: if target.hanviet.is_empty() {
                            String::new()
                        } else {
                            format!("Hán Việt: {}", target.hanviet)
                        },
                        correct_answer: target.hiragana.clone(),
                        options: opts,
                        correct_index: idx,
                        hint: target.meaning.clone(),
                    });
                }
                "fill_blank" => {
                    let Some(blanked) = make_fill_blank_sentence(&target) else {
                        continue;
                    };
                    let opts = build_unique_options(
                        &target.kanji,
                        distractors.iter().map(|d| d.kanji.as_str()),
                        &mut rng,
                    );
                    let Some(opts) = opts else { continue };
                    let idx = opts.iter().position(|x| x == &target.kanji).unwrap_or(0) as i32;
                    questions.push(QuizQuestion {
                        vocab_id: target.id.clone(),
                        mode: "fill_blank".to_string(),
                        prompt: blanked,
                        sub_prompt: target.example_vi.clone(),
                        correct_answer: target.kanji.clone(),
                        options: opts,
                        correct_index: idx,
                        hint: if target.hanviet.is_empty() {
                            target.hiragana.clone()
                        } else {
                            format!("{} ({})", target.hiragana, target.hanviet)
                        },
                    });
                }
                "listening" => {
                    let opts = build_unique_options(
                        &target.meaning,
                        distractors.iter().map(|d| d.meaning.as_str()),
                        &mut rng,
                    );
                    let Some(opts) = opts else { continue };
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
                    let opts = build_unique_options(
                        &target.meaning,
                        distractors.iter().map(|d| d.meaning.as_str()),
                        &mut rng,
                    );
                    let Some(opts) = opts else { continue };
                    let idx = opts.iter().position(|x| x == &target.meaning).unwrap_or(0) as i32;
                    let sub_prompt = if target.hanviet.is_empty() {
                        target.hiragana.clone()
                    } else {
                        format!("{} · {}", target.hiragana, target.hanviet)
                    };
                    questions.push(QuizQuestion {
                        vocab_id: target.id.clone(),
                        mode: "meaning".to_string(),
                        prompt: target.kanji.clone(),
                        sub_prompt,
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

    pub fn export_backup_json(&self) -> Result<String, KotoJpError> {
        let device_id = self.get_device_id()?;
        let exported_at = now_unix_ms();

        let mut cards = Vec::new();
        {
            let mut stmt = self.conn.prepare(
                "SELECT vocab_id, state, stability, difficulty, elapsed_days, scheduled_days,
                        reps, lapses, due_at, last_review, is_favorite, is_mastered, updated_at,
                        favorite_updated_at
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
                Ok(BackupReviewLog {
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
                Ok(BackupSetting {
                    key: r.get(0)?,
                    value: r.get(1)?,
                    updated_at: r.get(2)?,
                })
            })?;
            for r in rows {
                settings.push(r?);
            }
        }

        let (custom_vocab, user_notes) = self.export_ext_backup_items()?;
        let payload = BackupPayload {
            device_id,
            exported_at,
            cards,
            review_logs,
            settings,
            custom_vocab,
            user_notes,
        };
        Ok(serde_json::to_string_pretty(&payload)?)
    }

    /// Merge a `.kotojp` backup inside a single transaction while keeping `is_favorite`
    /// (with per-card timestamp sync for cross-device unfavorite) independent from FSRS progress.
    pub fn import_backup_json(
        &mut self,
        json_str: &str,
    ) -> Result<BackupImportResult, KotoJpError> {
        let clean = json_str.trim_start_matches('\u{FEFF}');
        let payload: BackupPayload = serde_json::from_str(clean)?;
        self.undo_stack.clear();
        let tx = self.conn.unchecked_transaction()?;
        let mut cards_updated = 0i32;
        let mut logs_added = 0i32;
        let mut settings_updated = 0i32;

        for c in &payload.cards {
            let local: Option<(i64, i32, i32, i64, i64)> = tx
                .query_row(
                    "SELECT updated_at, reps, is_favorite, last_review, COALESCE(favorite_updated_at, 0)
                     FROM srs_cards WHERE vocab_id = ?1",
                    params![c.vocab_id],
                    |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?, r.get(3)?, r.get(4)?)),
                )
                .optional()?;

            match local {
                None => {
                    tx.execute(
                        "INSERT INTO srs_cards
                         (vocab_id, state, stability, difficulty, elapsed_days, scheduled_days, reps, lapses, due_at, last_review, is_favorite, is_mastered, updated_at, favorite_updated_at)
                         VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12, ?13, ?14)",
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
                            c.favorite_updated_at,
                        ],
                    )?;
                    cards_updated += 1;
                }
                Some((local_ts, local_reps, local_fav_int, local_last_review, local_fav_ts)) => {
                    let local_fav = local_fav_int != 0;
                    // Resolve favorite flag via per-card favorite_updated_at timestamp so
                    // unfavoriting on one device propagates cleanly; fall back to OR for legacy backups.
                    let (merged_fav, merged_fav_ts) =
                        if c.favorite_updated_at > 0 || local_fav_ts > 0 {
                            if c.favorite_updated_at > local_fav_ts {
                                (c.is_favorite, c.favorite_updated_at)
                            } else {
                                (local_fav, local_fav_ts)
                            }
                        } else {
                            (local_fav || c.is_favorite, 0)
                        };

                    // Choose the richer/newer SRS progress independently of favorite toggles.
                    let take_incoming_srs = if c.reps != local_reps {
                        c.reps > local_reps || (c.last_review > local_last_review && c.state != 0)
                    } else if c.last_review != local_last_review {
                        c.last_review > local_last_review
                    } else {
                        c.updated_at > local_ts
                    };

                    if take_incoming_srs {
                        tx.execute(
                            "UPDATE srs_cards SET
                               state = ?2,
                               stability = ?3,
                               difficulty = ?4,
                               elapsed_days = ?5,
                               scheduled_days = ?6,
                               reps = ?7,
                               lapses = ?8,
                               due_at = ?9,
                               last_review = ?10,
                               is_favorite = ?11,
                               is_mastered = ?12,
                               updated_at = MAX(updated_at, ?13),
                               favorite_updated_at = ?14
                             WHERE vocab_id = ?1",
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
                                if merged_fav { 1 } else { 0 },
                                if c.is_mastered { 1 } else { 0 },
                                c.updated_at,
                                merged_fav_ts,
                            ],
                        )?;
                        cards_updated += 1;
                    } else if merged_fav != local_fav || merged_fav_ts != local_fav_ts {
                        tx.execute(
                            "UPDATE srs_cards SET is_favorite = ?2, favorite_updated_at = ?3 WHERE vocab_id = ?1",
                            params![c.vocab_id, if merged_fav { 1 } else { 0 }, merged_fav_ts],
                        )?;
                        cards_updated += 1;
                    }
                }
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
        let ext_updated =
            self.import_ext_backup_items(&payload.custom_vocab, &payload.user_notes)?;
        Ok(BackupImportResult {
            cards_merged: payload.cards.len() as i32,
            cards_updated: cards_updated + ext_updated,
            logs_added,
            settings_updated,
        })
    }
}

pub(crate) fn escape_like(input: &str) -> String {
    let mut out = String::with_capacity(input.len());
    for c in input.chars() {
        if matches!(c, '\\' | '%' | '_') {
            out.push('\\');
        }
        out.push(c);
    }
    out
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
    if terms.is_empty() {
        return String::new();
    }
    if !q_romaji.is_empty() && q_romaji != q_norm && q_romaji.is_ascii() {
        return format!("({}) OR ({}*)", terms.join(" "), q_romaji);
    }
    terms.join(" ")
}

fn build_unique_options<'a>(
    correct: &str,
    candidates: impl Iterator<Item = &'a str>,
    rng: &mut impl rand::Rng,
) -> Option<Vec<String>> {
    if correct.trim().is_empty() {
        return None;
    }
    let mut seen: HashSet<String> = HashSet::new();
    seen.insert(correct.trim().to_string());
    let mut opts = Vec::with_capacity(4);
    for c in candidates {
        let trimmed = c.trim();
        if trimmed.is_empty() {
            continue;
        }
        if seen.insert(trimmed.to_string()) {
            opts.push(trimmed.to_string());
            if opts.len() == 3 {
                break;
            }
        }
    }
    if opts.len() < 3 {
        return None;
    }
    opts.push(correct.trim().to_string());
    opts.shuffle(rng);
    Some(opts)
}

fn make_fill_blank_sentence(target: &VocabEntry) -> Option<String> {
    if target.example_jp.trim().is_empty() {
        return None;
    }
    // 1. Exact kanji match in example sentence
    if !target.kanji.is_empty() && target.example_jp.contains(&target.kanji) {
        return Some(target.example_jp.replace(&target.kanji, "（＿＿＿）"));
    }
    // 2. Match kanji stem before okurigana/brackets (e.g. `貼ります` -> `貼`, `投票する` -> `投票`)
    let stem: String = target
        .kanji
        .chars()
        .take_while(|c| crate::japanese::is_kanji_char(*c))
        .collect();
    if stem.chars().count() >= 2 && target.example_jp.contains(&stem) {
        return Some(target.example_jp.replace(&stem, "（＿＿＿）"));
    }
    // 3. Exact hiragana match if word is kana-only
    if !target.hiragana.is_empty() && target.example_jp.contains(&target.hiragana) {
        return Some(target.example_jp.replace(&target.hiragana, "（＿＿＿）"));
    }
    // Never leak an unblanked example sentence containing the answer.
    None
}

pub(crate) fn map_vocab_row(r: &rusqlite::Row<'_>) -> rusqlite::Result<VocabEntry> {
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
        is_favorite: r.get::<_, i32>(14)? != 0,
        is_mastered: r.get::<_, i32>(15)? != 0,
        srs_state: CardState::from_i32(r.get(16)?),
        due_at: r.get(17)?,
        reps: r.get(18)?,
        lapses: r.get(19)?,
        stability: r.get(20)?,
        difficulty: r.get(21)?,
    })
}

/// Convert `YYYY-MM-DD` to days since Unix epoch (Howard Hinnant's civil calendar math).
pub(crate) fn parse_ymd_to_days(ymd: &str) -> Option<i64> {
    let mut parts = ymd.split('-');
    let y: i64 = parts.next()?.parse().ok()?;
    let m: i64 = parts.next()?.parse().ok()?;
    let d: i64 = parts.next()?.parse().ok()?;
    let y = y - if m <= 2 { 1 } else { 0 };
    let era = if y >= 0 { y } else { y - 399 } / 400;
    let yoe = y - era * 400;
    let mp = m + if m > 2 { -3 } else { 9 };
    let doy = (153 * mp + 2) / 5 + d - 1;
    let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
    Some(era * 146_097 + doe - 719_468)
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
        favorite_updated_at: r.get(13)?,
    })
}

/// Expose furigana helper internally so tests/UI share identical logic.
pub fn furigana_for(surface: &str, reading: &str) -> Vec<crate::models::RubySegment> {
    parse_furigana(surface, reading)
}
