use crate::db::{escape_like, map_vocab_row, now_unix_ms, now_unix_sec, Database};
use crate::deinflect;
use crate::error::KotoJpError;
use crate::japanese::{
    is_kanji_char, katakana_to_hiragana, normalize_romaji, strip_vietnamese_diacritics,
};
use crate::models::{
    CustomVocabRecord, DailyStat, DeinflectionMatch, DictEntry, KanjiInfo, MaturityStats,
    QuickLookupResult, UserNoteRecord, VocabEntry,
};
use crate::romaji;
use crate::sync;
use rusqlite::{params, OptionalExtension};
use serde::Deserialize;
use std::collections::{HashMap, HashSet};

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
struct RawDictEntry {
    id: String,
    #[serde(default)]
    kanji: String,
    #[serde(default)]
    hiragana: String,
    #[serde(default)]
    romaji: String,
    #[serde(default)]
    hanviet: String,
    #[serde(default)]
    meaning_vi: String,
    #[serde(default)]
    meaning_en: String,
    #[serde(default)]
    word_type: String,
    #[serde(default)]
    pos_tags: String,
    #[serde(default)]
    level: String,
    #[serde(default = "default_pitch")]
    pitch_accent: i32,
    #[serde(default)]
    gairaigo_origin: String,
    #[serde(default)]
    example_jp: String,
    #[serde(default)]
    example_vi: String,
    #[serde(default)]
    freq_rank: i32,
    #[serde(default)]
    vocab_id: Option<String>,
}

fn default_pitch() -> i32 {
    -1
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
struct RawKanjiEntry {
    ch: String,
    #[serde(default)]
    hanviet: String,
    #[serde(default)]
    on_readings: String,
    #[serde(default)]
    kun_readings: String,
    #[serde(default)]
    meaning_vi: String,
    #[serde(default)]
    meaning_en: String,
    #[serde(default)]
    radical: String,
    #[serde(default)]
    stroke_count: i32,
    #[serde(default)]
    jlpt: String,
    #[serde(default)]
    grade: i32,
}

impl Database {
    pub(crate) fn init_ext_schema(&self) -> Result<(), KotoJpError> {
        self.conn.execute_batch(
            "
            CREATE TABLE IF NOT EXISTS dict_entries (
                id TEXT PRIMARY KEY,
                kanji TEXT NOT NULL,
                hiragana TEXT NOT NULL,
                hiragana_folded TEXT NOT NULL,
                romaji TEXT NOT NULL,
                romaji_norm TEXT NOT NULL,
                hanviet TEXT NOT NULL,
                hanviet_norm TEXT NOT NULL,
                meaning_vi TEXT NOT NULL,
                meaning_vi_norm TEXT NOT NULL,
                meaning_en TEXT NOT NULL,
                meaning_en_norm TEXT NOT NULL,
                word_type TEXT NOT NULL,
                pos_tags TEXT NOT NULL,
                level TEXT NOT NULL,
                pitch_accent INTEGER NOT NULL DEFAULT -1,
                gairaigo_origin TEXT NOT NULL,
                gairaigo_norm TEXT NOT NULL,
                example_jp TEXT NOT NULL,
                example_vi TEXT NOT NULL,
                freq_rank INTEGER NOT NULL DEFAULT 0,
                vocab_id TEXT
            );

            CREATE INDEX IF NOT EXISTS idx_dict_kanji ON dict_entries(kanji);
            CREATE INDEX IF NOT EXISTS idx_dict_hira ON dict_entries(hiragana_folded);
            CREATE INDEX IF NOT EXISTS idx_dict_romaji ON dict_entries(romaji_norm);
            CREATE INDEX IF NOT EXISTS idx_dict_freq ON dict_entries(freq_rank);

            CREATE VIRTUAL TABLE IF NOT EXISTS dict_fts USING fts5(
                id UNINDEXED,
                kanji,
                hiragana_folded,
                romaji_norm,
                hanviet_norm,
                meaning_vi_norm,
                meaning_en_norm,
                gairaigo_norm,
                tokenize='unicode61'
            );

            CREATE TABLE IF NOT EXISTS kanji_entries (
                ch TEXT PRIMARY KEY,
                hanviet TEXT NOT NULL,
                hanviet_norm TEXT NOT NULL,
                on_readings TEXT NOT NULL,
                kun_readings TEXT NOT NULL,
                meaning_vi TEXT NOT NULL,
                meaning_en TEXT NOT NULL,
                radical TEXT NOT NULL,
                stroke_count INTEGER NOT NULL DEFAULT 0,
                jlpt TEXT NOT NULL,
                grade INTEGER NOT NULL DEFAULT 0
            );

            CREATE TABLE IF NOT EXISTS custom_vocab (
                id TEXT PRIMARY KEY,
                kanji TEXT NOT NULL,
                hiragana TEXT NOT NULL,
                romaji TEXT NOT NULL,
                hanviet TEXT NOT NULL,
                meaning TEXT NOT NULL,
                word_type TEXT NOT NULL,
                level TEXT NOT NULL,
                example_jp TEXT NOT NULL,
                example_vi TEXT NOT NULL,
                note TEXT NOT NULL,
                updated_at INTEGER NOT NULL DEFAULT 0,
                deleted INTEGER NOT NULL DEFAULT 0
            );

            CREATE TABLE IF NOT EXISTS user_notes (
                vocab_id TEXT PRIMARY KEY,
                note TEXT NOT NULL,
                updated_at INTEGER NOT NULL DEFAULT 0
            );

            CREATE TABLE IF NOT EXISTS search_history (
                query TEXT PRIMARY KEY,
                searched_at INTEGER NOT NULL DEFAULT 0
            );
            ",
        )?;
        Ok(())
    }

    pub fn get_fsrs_retention(&self) -> f64 {
        self.get_setting("fsrs_retention")
            .ok()
            .flatten()
            .and_then(|s| s.parse::<f64>().ok())
            .filter(|&r| (0.75..=0.97).contains(&r))
            .unwrap_or(0.90)
    }

    pub fn dict_count(&self) -> Result<i32, KotoJpError> {
        Ok(self
            .conn
            .query_row("SELECT COUNT(*) FROM dict_entries", [], |r| r.get(0))?)
    }

    pub fn kanji_count(&self) -> Result<i32, KotoJpError> {
        Ok(self
            .conn
            .query_row("SELECT COUNT(*) FROM kanji_entries", [], |r| r.get(0))?)
    }

    pub fn custom_vocab_count(&self) -> Result<i32, KotoJpError> {
        Ok(self
            .conn
            .query_row("SELECT COUNT(*) FROM vocab WHERE lesson = 0", [], |r| {
                r.get(0)
            })?)
    }

    pub fn import_dictionary_pack_gzip(&self, gz_bytes: &[u8]) -> Result<i32, KotoJpError> {
        let json_str = sync::gunzip_utf8(gz_bytes)?;
        let items: Vec<RawDictEntry> = serde_json::from_str(&json_str)?;

        let tx = self.conn.unchecked_transaction()?;
        tx.execute("DELETE FROM dict_entries", [])?;
        tx.execute("DELETE FROM dict_fts", [])?;
        {
            let mut stmt = tx.prepare(
                "INSERT OR REPLACE INTO dict_entries (
                    id, kanji, hiragana, hiragana_folded, romaji, romaji_norm,
                    hanviet, hanviet_norm, meaning_vi, meaning_vi_norm,
                    meaning_en, meaning_en_norm, word_type, pos_tags, level,
                    pitch_accent, gairaigo_origin, gairaigo_norm,
                    example_jp, example_vi, freq_rank, vocab_id
                 ) VALUES (
                    ?1, ?2, ?3, ?4, ?5, ?6,
                    ?7, ?8, ?9, ?10,
                    ?11, ?12, ?13, ?14, ?15,
                    ?16, ?17, ?18,
                    ?19, ?20, ?21, ?22
                 )",
            )?;
            let mut fts_stmt = tx.prepare(
                "INSERT INTO dict_fts (
                    id, kanji, hiragana_folded, romaji_norm, hanviet_norm,
                    meaning_vi_norm, meaning_en_norm, gairaigo_norm
                 ) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8)",
            )?;

            for it in &items {
                let h_fold = katakana_to_hiragana(&it.hiragana);
                let r_norm = normalize_romaji(&it.romaji);
                let hv_norm = strip_vietnamese_diacritics(&it.hanviet);
                let mvi_norm = strip_vietnamese_diacritics(&it.meaning_vi);
                let men_norm = it.meaning_en.to_ascii_lowercase();
                let g_norm = strip_vietnamese_diacritics(&it.gairaigo_origin);
                stmt.execute(params![
                    it.id,
                    it.kanji,
                    it.hiragana,
                    h_fold,
                    it.romaji,
                    r_norm,
                    it.hanviet,
                    hv_norm,
                    it.meaning_vi,
                    mvi_norm,
                    it.meaning_en,
                    men_norm,
                    it.word_type,
                    it.pos_tags,
                    it.level,
                    it.pitch_accent,
                    it.gairaigo_origin,
                    g_norm,
                    it.example_jp,
                    it.example_vi,
                    it.freq_rank,
                    it.vocab_id,
                ])?;
                fts_stmt.execute(params![
                    it.id,
                    it.kanji,
                    h_fold,
                    format!("{} {}", it.romaji.to_ascii_lowercase(), r_norm),
                    hv_norm,
                    mvi_norm,
                    men_norm,
                    g_norm,
                ])?;
            }
        }
        tx.commit()?;
        Ok(items.len() as i32)
    }

    pub fn import_kanji_pack_gzip(&self, gz_bytes: &[u8]) -> Result<i32, KotoJpError> {
        let json_str = sync::gunzip_utf8(gz_bytes)?;
        let items: Vec<RawKanjiEntry> = serde_json::from_str(&json_str)?;

        let tx = self.conn.unchecked_transaction()?;
        tx.execute("DELETE FROM kanji_entries", [])?;
        {
            let mut stmt = tx.prepare(
                "INSERT OR REPLACE INTO kanji_entries (
                    ch, hanviet, hanviet_norm, on_readings, kun_readings,
                    meaning_vi, meaning_en, radical, stroke_count, jlpt, grade
                 ) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11)",
            )?;
            for k in &items {
                stmt.execute(params![
                    k.ch,
                    k.hanviet,
                    strip_vietnamese_diacritics(&k.hanviet),
                    k.on_readings,
                    k.kun_readings,
                    k.meaning_vi,
                    k.meaning_en,
                    k.radical,
                    k.stroke_count,
                    k.jlpt,
                    k.grade,
                ])?;
            }
        }
        tx.commit()?;
        Ok(items.len() as i32)
    }

    /// Unified fast lookup across curated N3, extended N5–N1 JMdict, and user mined words.
    /// Supports Kanji, Hiragana, Katakana, Romaji, accent-stripped Vietnamese, English,
    /// Gairaigo loanword origin, AND automatic verb/adjective deinflection.
    /// `source_filter`: 0=All, 1=Curriculum N3, 2=Extended N5–N1, 3=My Mined Words.
    pub fn quick_lookup(
        &self,
        query: &str,
        source_filter: i32,
        limit: i32,
        offset: i32,
    ) -> Result<QuickLookupResult, KotoJpError> {
        let q = query.trim();
        let max_rows = limit.clamp(1, 200);
        let skip = offset.max(0);

        if source_filter == 3 {
            let entries = self.query_mined_as_dict(q, max_rows, skip)?;
            return Ok(QuickLookupResult {
                query: q.to_string(),
                deinflections: Vec::new(),
                entries,
            });
        }

        let source_sql = match source_filter {
            1 => " AND d.vocab_id IS NOT NULL ",
            2 => " AND d.vocab_id IS NULL ",
            _ => "",
        };

        if q.is_empty() {
            let sql = format!(
                "SELECT d.id, d.kanji, d.hiragana, d.romaji, d.hanviet,
                        d.meaning_vi, d.meaning_en, d.word_type, d.pos_tags,
                        d.level, d.pitch_accent, d.gairaigo_origin,
                        d.example_jp, d.example_vi, d.vocab_id, d.freq_rank,
                        CASE WHEN d.vocab_id IS NOT NULL OR EXISTS(SELECT 1 FROM vocab v WHERE v.id = d.id) THEN 1 ELSE 0 END AS in_srs
                 FROM dict_entries d
                 WHERE 1=1 {source_sql}
                 ORDER BY d.freq_rank ASC
                 LIMIT ?1 OFFSET ?2"
            );
            let mut stmt = self.conn.prepare(&sql)?;
            let rows = stmt.query_map(params![max_rows, skip], map_dict_row)?;
            let mut entries = Vec::new();
            for r in rows {
                entries.push(r?);
            }
            return Ok(QuickLookupResult {
                query: String::new(),
                deinflections: Vec::new(),
                entries,
            });
        }

        let q_hira = katakana_to_hiragana(q);
        let q_norm = strip_vietnamese_diacritics(q);
        let q_romaji = normalize_romaji(&q_norm);
        let is_latin = romaji::is_latin_query(q);
        let romaji_hira = if is_latin {
            romaji::romaji_to_hiragana(q)
        } else {
            String::new()
        };

        // Run deinflection on direct JP input and (if Latin) converted Hiragana
        let mut raw_deinf = deinflect::deinflect(&q_hira);
        if is_latin && !romaji_hira.is_empty() && romaji_hira != q_hira {
            raw_deinf.extend(deinflect::deinflect(&romaji_hira));
        }
        let mut seen_base = HashSet::new();
        let mut base_reasons: HashMap<String, String> = HashMap::new();
        let mut base_candidates = Vec::new();
        for c in raw_deinf {
            if seen_base.insert(c.base_form.clone()) {
                let reason_str = c.reasons.join(" ← ");
                base_reasons.insert(c.base_form.clone(), reason_str);
                base_candidates.push(c.base_form);
            }
        }

        let mut seen_ids = HashSet::new();
        let mut results = Vec::new();
        let mut matched_deinflections = Vec::new();

        // 1. Exact/prefix/substring match on dict_entries (highest precision)
        let esc_raw = escape_like(q);
        let esc_hira = escape_like(&q_hira);
        let esc_norm = escape_like(&q_norm);
        let esc_romaji = if q_romaji.is_empty() {
            esc_norm.clone()
        } else {
            escape_like(&q_romaji)
        };
        let esc_rhira = if romaji_hira.is_empty() {
            esc_hira.clone()
        } else {
            escape_like(&romaji_hira)
        };

        let sql = format!(
            "SELECT d.id, d.kanji, d.hiragana, d.romaji, d.hanviet,
                    d.meaning_vi, d.meaning_en, d.word_type, d.pos_tags,
                    d.level, d.pitch_accent, d.gairaigo_origin,
                    d.example_jp, d.example_vi, d.vocab_id, d.freq_rank,
                    CASE WHEN d.vocab_id IS NOT NULL OR EXISTS(SELECT 1 FROM vocab v WHERE v.id = d.id) THEN 1 ELSE 0 END AS in_srs
             FROM dict_entries d
             WHERE (
                d.kanji LIKE ?1 ESCAPE '\\'
                OR d.hiragana_folded LIKE ?2 ESCAPE '\\'
                OR d.hiragana_folded LIKE ?5 ESCAPE '\\'
                OR d.romaji_norm LIKE ?4 ESCAPE '\\'
                OR d.hanviet_norm LIKE ?3 ESCAPE '\\'
                OR d.meaning_vi_norm LIKE ?3 ESCAPE '\\'
                OR d.meaning_en_norm LIKE ?3 ESCAPE '\\'
                OR d.gairaigo_norm LIKE ?3 ESCAPE '\\'
             ) {source_sql}
             ORDER BY
                CASE
                  WHEN d.kanji = ?6 OR d.hiragana_folded = ?7 OR d.hiragana_folded = ?8 OR d.romaji_norm = ?9 THEN 0
                  WHEN d.meaning_en_norm = ?10 OR d.meaning_vi_norm = ?10 THEN 1
                  WHEN d.kanji LIKE ?11 ESCAPE '\\' OR d.hiragana_folded LIKE ?12 ESCAPE '\\' OR d.hiragana_folded LIKE ?13 ESCAPE '\\' THEN 2
                  WHEN d.romaji_norm LIKE ?14 ESCAPE '\\' OR d.hanviet_norm LIKE ?15 ESCAPE '\\' THEN 3
                  WHEN d.meaning_vi_norm LIKE ?3 ESCAPE '\\' OR d.gairaigo_norm LIKE ?3 ESCAPE '\\' THEN 4
                  ELSE 5
                END ASC,
                CASE WHEN d.vocab_id IS NOT NULL THEN 0 ELSE 1 END ASC,
                d.freq_rank ASC
             LIMIT ?16 OFFSET ?17"
        );
        let like_raw = format!("%{esc_raw}%");
        let like_hira = format!("%{esc_hira}%");
        let like_norm = format!("%{esc_norm}%");
        let like_romaji = format!("%{esc_romaji}%");
        let like_rhira = format!("%{esc_rhira}%");
        let pre_raw = format!("{esc_raw}%");
        let pre_hira = format!("{esc_hira}%");
        let pre_rhira = format!("{esc_rhira}%");
        let pre_romaji = format!("{esc_romaji}%");
        let pre_norm = format!("{esc_norm}%");

        {
            let mut stmt = self.conn.prepare(&sql)?;
            let rows = stmt.query_map(
                params![
                    like_raw,
                    like_hira,
                    like_norm,
                    like_romaji,
                    like_rhira,
                    q,
                    q_hira,
                    romaji_hira,
                    q_romaji,
                    q_norm,
                    pre_raw,
                    pre_hira,
                    pre_rhira,
                    pre_romaji,
                    pre_norm,
                    max_rows,
                    skip,
                ],
                map_dict_row,
            )?;
            for r in rows {
                let e = r?;
                if seen_ids.insert(e.id.clone()) {
                    results.push(e);
                }
            }
        }

        // 2. Match deinflected dictionary base forms (only on first page to keep pagination deterministic)
        if skip == 0 && !base_candidates.is_empty() {
            let mut d_stmt = self.conn.prepare(&format!(
                "SELECT d.id, d.kanji, d.hiragana, d.romaji, d.hanviet,
                        d.meaning_vi, d.meaning_en, d.word_type, d.pos_tags,
                        d.level, d.pitch_accent, d.gairaigo_origin,
                        d.example_jp, d.example_vi, d.vocab_id, d.freq_rank,
                        CASE WHEN d.vocab_id IS NOT NULL OR EXISTS(SELECT 1 FROM vocab v WHERE v.id = d.id) THEN 1 ELSE 0 END AS in_srs
                 FROM dict_entries d
                 WHERE (d.kanji = ?1 OR d.hiragana_folded = ?1) {source_sql}
                 ORDER BY d.freq_rank ASC
                 LIMIT 3"
            ))?;
            let mut deinf_hits = Vec::new();
            for base in &base_candidates {
                let rows = d_stmt.query_map(params![base], map_dict_row)?;
                for r in rows.flatten() {
                    if let Some(reason) = base_reasons.get(base) {
                        if matched_deinflections.len() < 4
                            && !matched_deinflections
                                .iter()
                                .any(|m: &DeinflectionMatch| m.base_form == r.kanji)
                        {
                            matched_deinflections.push(DeinflectionMatch {
                                surface: q.to_string(),
                                base_form: r.kanji.clone(),
                                reason: reason.clone(),
                            });
                        }
                    }
                    if seen_ids.insert(r.id.clone()) {
                        deinf_hits.push(r);
                    }
                }
                if deinf_hits.len() >= 12 {
                    break;
                }
            }
            if !deinf_hits.is_empty() {
                // Prioritize deinflected base hits right at the top when no exact hit existed!
                let has_exact = results
                    .first()
                    .map(|e| e.kanji == q || e.hiragana == q_hira || e.romaji == q_romaji)
                    .unwrap_or(false);
                if has_exact {
                    results.extend(deinf_hits);
                } else {
                    deinf_hits.extend(results);
                    results = deinf_hits;
                }
                results.truncate(max_rows as usize);
            }
        }

        // 3. FTS5 multi-word fallback (e.g. "part time job", "di bau cu")
        if (results.len() as i32) < max_rows && skip == 0 {
            let fts_terms: Vec<String> = q_norm
                .split_whitespace()
                .map(|w| {
                    w.chars()
                        .filter(|c| c.is_alphanumeric())
                        .collect::<String>()
                })
                .filter(|s| !s.is_empty())
                .map(|s| format!("{s}*"))
                .collect();
            if !fts_terms.is_empty() {
                let fts_q = fts_terms.join(" ");
                let fts_sql = format!(
                    "SELECT d.id, d.kanji, d.hiragana, d.romaji, d.hanviet,
                            d.meaning_vi, d.meaning_en, d.word_type, d.pos_tags,
                            d.level, d.pitch_accent, d.gairaigo_origin,
                            d.example_jp, d.example_vi, d.vocab_id, d.freq_rank,
                            CASE WHEN d.vocab_id IS NOT NULL OR EXISTS(SELECT 1 FROM vocab v WHERE v.id = d.id) THEN 1 ELSE 0 END AS in_srs
                     FROM dict_fts f
                     JOIN dict_entries d ON d.id = f.id
                     WHERE dict_fts MATCH ?1 {source_sql}
                     ORDER BY bm25(dict_fts, 0.0, 12.0, 10.0, 8.0, 6.0, 6.0, 5.0, 4.0)
                     LIMIT ?2"
                );
                if let Ok(mut stmt) = self.conn.prepare(&fts_sql) {
                    if let Ok(rows) = stmt.query_map(params![fts_q, max_rows], map_dict_row) {
                        for r in rows.flatten() {
                            if seen_ids.insert(r.id.clone()) {
                                results.push(r);
                                if results.len() as i32 >= max_rows {
                                    break;
                                }
                            }
                        }
                    }
                }
            }
        }

        Ok(QuickLookupResult {
            query: q.to_string(),
            deinflections: matched_deinflections,
            entries: results,
        })
    }

    fn query_mined_as_dict(
        &self,
        query: &str,
        limit: i32,
        offset: i32,
    ) -> Result<Vec<DictEntry>, KotoJpError> {
        let q = query.trim();
        let mut out = Vec::new();
        if q.is_empty() {
            let mut stmt = self.conn.prepare(
                "SELECT id, kanji, hiragana, romaji, hanviet, meaning, word_type, level, example_jp, example_vi
                 FROM vocab WHERE lesson = 0 ORDER BY id ASC LIMIT ?1 OFFSET ?2",
            )?;
            let rows = stmt.query_map(params![limit, offset], |r| {
                let id: String = r.get(0)?;
                Ok(DictEntry {
                    vocab_id: Some(id.clone()),
                    id,
                    kanji: r.get(1)?,
                    hiragana: r.get(2)?,
                    romaji: r.get(3)?,
                    hanviet: r.get(4)?,
                    meaning_vi: r.get(5)?,
                    meaning_en: String::new(),
                    word_type: r.get(6)?,
                    pos_tags: String::new(),
                    level: r.get(7)?,
                    pitch_accent: -1,
                    gairaigo_origin: String::new(),
                    example_jp: r.get(8)?,
                    example_vi: r.get(9)?,
                    is_in_srs: true,
                    freq_rank: 0,
                })
            })?;
            for r in rows {
                out.push(r?);
            }
        } else {
            let like = format!("%{}%", escape_like(&strip_vietnamese_diacritics(q)));
            let like_raw = format!("%{}%", escape_like(q));
            let mut stmt = self.conn.prepare(
                "SELECT id, kanji, hiragana, romaji, hanviet, meaning, word_type, level, example_jp, example_vi
                 FROM vocab
                 WHERE lesson = 0 AND (kanji LIKE ?1 ESCAPE '\\' OR hiragana LIKE ?1 ESCAPE '\\' OR romaji_norm LIKE ?2 ESCAPE '\\' OR meaning_norm LIKE ?2 ESCAPE '\\' OR hanviet_norm LIKE ?2 ESCAPE '\\')
                 ORDER BY id ASC LIMIT ?3 OFFSET ?4",
            )?;
            let rows = stmt.query_map(params![like_raw, like, limit, offset], |r| {
                let id: String = r.get(0)?;
                Ok(DictEntry {
                    vocab_id: Some(id.clone()),
                    id,
                    kanji: r.get(1)?,
                    hiragana: r.get(2)?,
                    romaji: r.get(3)?,
                    hanviet: r.get(4)?,
                    meaning_vi: r.get(5)?,
                    meaning_en: String::new(),
                    word_type: r.get(6)?,
                    pos_tags: String::new(),
                    level: r.get(7)?,
                    pitch_accent: -1,
                    gairaigo_origin: String::new(),
                    example_jp: r.get(8)?,
                    example_vi: r.get(9)?,
                    is_in_srs: true,
                    freq_rank: 0,
                })
            })?;
            for r in rows {
                out.push(r?);
            }
        }
        Ok(out)
    }

    pub fn get_dict_entry_by_id(&self, id: &str) -> Result<Option<DictEntry>, KotoJpError> {
        let mut stmt = self.conn.prepare(
            "SELECT d.id, d.kanji, d.hiragana, d.romaji, d.hanviet,
                    d.meaning_vi, d.meaning_en, d.word_type, d.pos_tags,
                    d.level, d.pitch_accent, d.gairaigo_origin,
                    d.example_jp, d.example_vi, d.vocab_id, d.freq_rank,
                    CASE WHEN d.vocab_id IS NOT NULL OR EXISTS(SELECT 1 FROM vocab v WHERE v.id = d.id) THEN 1 ELSE 0 END AS in_srs
             FROM dict_entries d
             WHERE d.id = ?1 OR d.vocab_id = ?1
             LIMIT 1",
        )?;
        Ok(stmt.query_row(params![id], map_dict_row).optional()?)
    }

    pub fn lookup_kanji_breakdown(&self, text: &str) -> Result<Vec<KanjiInfo>, KotoJpError> {
        let mut seen = HashSet::new();
        let mut out = Vec::new();
        let mut stmt = self.conn.prepare(
            "SELECT ch, hanviet, on_readings, kun_readings, meaning_vi, meaning_en, radical, stroke_count, jlpt, grade
             FROM kanji_entries WHERE ch = ?1",
        )?;
        for ch in text.chars() {
            if !is_kanji_char(ch) || ch == '々' {
                continue;
            }
            let s = ch.to_string();
            if !seen.insert(s.clone()) {
                continue;
            }
            if let Some(info) = stmt
                .query_row(params![s], |r| {
                    Ok(KanjiInfo {
                        character: r.get(0)?,
                        hanviet: r.get(1)?,
                        on_readings: r.get(2)?,
                        kun_readings: r.get(3)?,
                        meaning_vi: r.get(4)?,
                        meaning_en: r.get(5)?,
                        radical: r.get(6)?,
                        stroke_count: r.get(7)?,
                        jlpt: r.get(8)?,
                        grade: r.get(9)?,
                    })
                })
                .optional()?
            {
                out.push(info);
            }
        }
        Ok(out)
    }

    pub fn find_kanji_compounds(
        &self,
        kanji_ch: &str,
        limit: i32,
    ) -> Result<Vec<DictEntry>, KotoJpError> {
        let ch = kanji_ch.trim();
        if ch.is_empty() {
            return Ok(Vec::new());
        }
        let like = format!("%{}%", escape_like(ch));
        let mut stmt = self.conn.prepare(
            "SELECT d.id, d.kanji, d.hiragana, d.romaji, d.hanviet,
                    d.meaning_vi, d.meaning_en, d.word_type, d.pos_tags,
                    d.level, d.pitch_accent, d.gairaigo_origin,
                    d.example_jp, d.example_vi, d.vocab_id, d.freq_rank,
                    CASE WHEN d.vocab_id IS NOT NULL OR EXISTS(SELECT 1 FROM vocab v WHERE v.id = d.id) THEN 1 ELSE 0 END AS in_srs
             FROM dict_entries d
             WHERE d.kanji LIKE ?1 ESCAPE '\\'
             ORDER BY d.freq_rank ASC
             LIMIT ?2",
        )?;
        let rows = stmt.query_map(params![like, limit.clamp(1, 50)], map_dict_row)?;
        let mut out = Vec::new();
        for r in rows {
            out.push(r?);
        }
        Ok(out)
    }

    /// Mine any extended dictionary entry into the SRS deck (`lesson = 0`, "Từ của tôi").
    pub fn mine_dict_entry_to_srs(&self, dict_id: &str) -> Result<VocabEntry, KotoJpError> {
        let entry =
            self.get_dict_entry_by_id(dict_id)?
                .ok_or_else(|| KotoJpError::InvalidInput {
                    msg: "Không tìm thấy mục từ điển để thêm vào SRS.".into(),
                })?;

        let target_id = entry.vocab_id.clone().unwrap_or_else(|| entry.id.clone());
        if let Some(existing) = self.get_vocab_by_id(&target_id)? {
            return Ok(existing);
        }

        let meaning = if !entry.meaning_vi.is_empty() {
            entry.meaning_vi.clone()
        } else {
            entry.meaning_en.clone()
        };
        let now_m = now_unix_ms();
        let tx = self.conn.unchecked_transaction()?;
        tx.execute(
            "INSERT OR REPLACE INTO custom_vocab
             (id, kanji, hiragana, romaji, hanviet, meaning, word_type, level, example_jp, example_vi, note, updated_at, deleted)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, '', ?11, 0)",
            params![
                target_id,
                entry.kanji,
                entry.hiragana,
                entry.romaji,
                entry.hanviet,
                meaning,
                entry.word_type,
                if entry.level == "EXP" { "Của tôi" } else { &entry.level },
                entry.example_jp,
                entry.example_vi,
                now_m,
            ],
        )?;
        self.upsert_custom_into_vocab(
            &tx,
            &target_id,
            &entry.kanji,
            &entry.hiragana,
            &entry.romaji,
            &entry.hanviet,
            &meaning,
            &entry.word_type,
            if entry.level == "EXP" {
                "Của tôi"
            } else {
                &entry.level
            },
            &entry.example_jp,
            &entry.example_vi,
            "",
        )?;
        tx.commit()?;

        self.get_vocab_by_id(&target_id)?
            .ok_or_else(|| KotoJpError::Database {
                msg: "Không thể đọc lại từ vừa thêm.".into(),
            })
    }

    #[allow(clippy::too_many_arguments)]
    fn upsert_custom_into_vocab(
        &self,
        tx: &rusqlite::Transaction<'_>,
        id: &str,
        kanji: &str,
        hiragana: &str,
        romaji: &str,
        hanviet: &str,
        meaning: &str,
        word_type: &str,
        level: &str,
        example_jp: &str,
        example_vi: &str,
        note: &str,
    ) -> Result<(), KotoJpError> {
        let romaji_norm = normalize_romaji(romaji);
        let hanviet_norm = strip_vietnamese_diacritics(hanviet);
        let meaning_norm = strip_vietnamese_diacritics(meaning);
        let hira_folded = katakana_to_hiragana(hiragana);
        let ex_vi_norm = strip_vietnamese_diacritics(example_vi);

        tx.execute(
            "INSERT OR REPLACE INTO vocab
             (id, lesson, lesson_title, kanji, hiragana, romaji, romaji_norm, hanviet, hanviet_norm,
              meaning, meaning_norm, word_type, level, example_jp, example_romaji, example_vi, note)
             VALUES (?1, 0, 'Từ của tôi (Mined)', ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12, '', ?13, ?14)",
            params![
                id, kanji, hiragana, romaji, romaji_norm, hanviet, hanviet_norm,
                meaning, meaning_norm, word_type, level, example_jp, example_vi, note
            ],
        )?;
        tx.execute("DELETE FROM vocab_fts WHERE id = ?1", params![id])?;
        tx.execute(
            "INSERT INTO vocab_fts (id, kanji, hiragana, romaji_norm, hanviet_norm, meaning_norm, example_jp, note)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8)",
            params![
                id,
                kanji,
                hira_folded,
                format!("{} {}", romaji, romaji_norm),
                hanviet_norm,
                format!("{} {}", meaning_norm, ex_vi_norm),
                example_jp,
                strip_vietnamese_diacritics(note),
            ],
        )?;
        tx.execute(
            "INSERT OR IGNORE INTO srs_cards
             (vocab_id, state, stability, difficulty, elapsed_days, scheduled_days, reps, lapses, due_at, last_review, is_favorite, is_mastered, updated_at, favorite_updated_at)
             VALUES (?1, 0, 0.0, 0.0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0)",
            params![id],
        )?;
        Ok(())
    }

    pub fn get_custom_vocab_cards(&self, limit: i32) -> Result<Vec<VocabEntry>, KotoJpError> {
        let mut stmt = self.conn.prepare(
            "SELECT v.id, v.lesson, v.lesson_title, v.kanji, v.hiragana, v.romaji, v.hanviet,
                    v.meaning, v.word_type, v.level, v.example_jp, v.example_romaji, v.example_vi,
                    v.note,
                    COALESCE(s.is_favorite, 0), COALESCE(s.is_mastered, 0), COALESCE(s.state, 0),
                    COALESCE(s.due_at, 0), COALESCE(s.reps, 0), COALESCE(s.lapses, 0),
                    COALESCE(s.stability, 0.0), COALESCE(s.difficulty, 0.0)
             FROM vocab v
             LEFT JOIN srs_cards s ON v.id = s.vocab_id
             WHERE v.lesson = 0
             ORDER BY COALESCE(s.due_at, 0) ASC, v.id ASC
             LIMIT ?1",
        )?;
        let rows = stmt.query_map(params![limit.clamp(1, 500)], map_vocab_row)?;
        let mut out = Vec::new();
        for r in rows {
            out.push(r?);
        }
        Ok(out)
    }

    pub fn get_user_note(&self, vocab_id: &str) -> Result<String, KotoJpError> {
        let note = self
            .conn
            .query_row(
                "SELECT note FROM user_notes WHERE vocab_id = ?1",
                params![vocab_id],
                |r| r.get::<_, String>(0),
            )
            .optional()?
            .unwrap_or_default();
        Ok(note)
    }

    pub fn set_user_note(&self, vocab_id: &str, note: &str) -> Result<(), KotoJpError> {
        let now_m = now_unix_ms();
        self.conn.execute(
            "INSERT INTO user_notes (vocab_id, note, updated_at) VALUES (?1, ?2, ?3)
             ON CONFLICT(vocab_id) DO UPDATE SET note = excluded.note, updated_at = excluded.updated_at",
            params![vocab_id, note.trim(), now_m],
        )?;
        Ok(())
    }

    pub fn record_search_history(&self, query: &str) -> Result<(), KotoJpError> {
        let clean = query.trim();
        if clean.is_empty() || clean.chars().count() > 64 {
            return Ok(());
        }
        let now_m = now_unix_ms();
        self.conn.execute(
            "INSERT INTO search_history (query, searched_at) VALUES (?1, ?2)
             ON CONFLICT(query) DO UPDATE SET searched_at = excluded.searched_at",
            params![clean, now_m],
        )?;
        self.conn.execute(
            "DELETE FROM search_history WHERE query NOT IN (
                SELECT query FROM search_history ORDER BY searched_at DESC LIMIT 50
             )",
            [],
        )?;
        Ok(())
    }

    pub fn get_search_history(&self, limit: i32) -> Result<Vec<String>, KotoJpError> {
        let mut stmt = self
            .conn
            .prepare("SELECT query FROM search_history ORDER BY searched_at DESC LIMIT ?1")?;
        let rows = stmt.query_map(params![limit.clamp(1, 50)], |r| r.get(0))?;
        let mut out = Vec::new();
        for r in rows {
            out.push(r?);
        }
        Ok(out)
    }

    pub fn clear_search_history(&self) -> Result<(), KotoJpError> {
        self.conn.execute("DELETE FROM search_history", [])?;
        Ok(())
    }

    /// 14-day SRS review forecast starting from today (index 0 includes overdue due cards).
    pub fn get_review_forecast(&self, days: i32) -> Result<Vec<DailyStat>, KotoJpError> {
        let n_days = days.clamp(1, 60);
        let now = now_unix_sec();
        let today_str: String = self.conn.query_row(
            "SELECT date(?1, 'unixepoch', 'localtime')",
            params![now],
            |r| r.get(0),
        )?;

        let mut counts: HashMap<String, i32> = HashMap::new();
        let mut overdue = 0i32;
        {
            let mut stmt = self.conn.prepare(
                "SELECT date(s.due_at, 'unixepoch', 'localtime') AS d, COUNT(*)
                 FROM vocab v
                 JOIN srs_cards s ON v.id = s.vocab_id
                 WHERE s.state != 0 AND s.due_at > 0
                 GROUP BY d",
            )?;
            let rows = stmt.query_map([], |r| Ok((r.get::<_, String>(0)?, r.get::<_, i32>(1)?)))?;
            for r in rows {
                let (d, c) = r?;
                if d <= today_str {
                    overdue += c;
                } else {
                    counts.insert(d, c);
                }
            }
        }

        let mut out = Vec::with_capacity(n_days as usize);
        let mut stmt = self.conn.prepare(
            "WITH RECURSIVE dates(d, idx) AS (
                SELECT ?1, 0
                UNION ALL
                SELECT date(d, '+1 day'), idx + 1 FROM dates WHERE idx < ?2
             )
             SELECT d FROM dates ORDER BY idx ASC",
        )?;
        let rows = stmt.query_map(params![today_str, n_days - 1], |r| r.get::<_, String>(0))?;
        for (i, r) in rows.enumerate() {
            let d = r?;
            let count = if i == 0 {
                overdue
            } else {
                *counts.get(&d).unwrap_or(&0)
            };
            out.push(DailyStat { date: d, count });
        }
        Ok(out)
    }

    /// Card maturity distribution across all vocabulary (canonical N3 + mined custom words).
    pub fn get_card_maturity_stats(&self) -> Result<MaturityStats, KotoJpError> {
        let (new_c, learning_c, young_c, mature_c): (i32, i32, i32, i32) = self.conn.query_row(
            "SELECT
                SUM(CASE WHEN COALESCE(s.state, 0) = 0 THEN 1 ELSE 0 END),
                SUM(CASE WHEN COALESCE(s.state, 0) IN (1, 3) THEN 1 ELSE 0 END),
                SUM(CASE WHEN COALESCE(s.state, 0) = 2 AND COALESCE(s.scheduled_days, 0) < 14 THEN 1 ELSE 0 END),
                SUM(CASE WHEN COALESCE(s.state, 0) = 2 AND COALESCE(s.scheduled_days, 0) >= 14 THEN 1 ELSE 0 END)
             FROM vocab v
             LEFT JOIN srs_cards s ON v.id = s.vocab_id",
            [],
            |r| {
                Ok((
                    r.get::<_, Option<i32>>(0)?.unwrap_or(0),
                    r.get::<_, Option<i32>>(1)?.unwrap_or(0),
                    r.get::<_, Option<i32>>(2)?.unwrap_or(0),
                    r.get::<_, Option<i32>>(3)?.unwrap_or(0),
                ))
            },
        )?;
        Ok(MaturityStats {
            new_count: new_c,
            learning_count: learning_c,
            young_count: young_c,
            mature_count: mature_c,
        })
    }

    pub(crate) fn export_ext_backup_items(
        &self,
    ) -> Result<(Vec<CustomVocabRecord>, Vec<UserNoteRecord>), KotoJpError> {
        let mut custom = Vec::new();
        {
            let mut stmt = self.conn.prepare(
                "SELECT id, kanji, hiragana, romaji, hanviet, meaning, word_type, level, example_jp, example_vi, note, updated_at, deleted
                 FROM custom_vocab",
            )?;
            let rows = stmt.query_map([], |r| {
                Ok(CustomVocabRecord {
                    id: r.get(0)?,
                    kanji: r.get(1)?,
                    hiragana: r.get(2)?,
                    romaji: r.get(3)?,
                    hanviet: r.get(4)?,
                    meaning: r.get(5)?,
                    word_type: r.get(6)?,
                    level: r.get(7)?,
                    example_jp: r.get(8)?,
                    example_vi: r.get(9)?,
                    note: r.get(10)?,
                    updated_at: r.get(11)?,
                    deleted: r.get::<_, i32>(12)? != 0,
                })
            })?;
            for r in rows {
                custom.push(r?);
            }
        }

        let mut notes = Vec::new();
        {
            let mut stmt = self
                .conn
                .prepare("SELECT vocab_id, note, updated_at FROM user_notes")?;
            let rows = stmt.query_map([], |r| {
                Ok(UserNoteRecord {
                    vocab_id: r.get(0)?,
                    note: r.get(1)?,
                    updated_at: r.get(2)?,
                })
            })?;
            for r in rows {
                notes.push(r?);
            }
        }

        Ok((custom, notes))
    }

    pub(crate) fn import_ext_backup_items(
        &mut self,
        custom_vocab: &[CustomVocabRecord],
        user_notes: &[UserNoteRecord],
    ) -> Result<i32, KotoJpError> {
        let tx = self.conn.unchecked_transaction()?;
        let mut changed = 0i32;

        for cv in custom_vocab {
            let local_ts: Option<i64> = tx
                .query_row(
                    "SELECT updated_at FROM custom_vocab WHERE id = ?1",
                    params![cv.id],
                    |r| r.get(0),
                )
                .optional()?;
            if local_ts.map(|t| cv.updated_at > t).unwrap_or(true) {
                tx.execute(
                    "INSERT OR REPLACE INTO custom_vocab
                     (id, kanji, hiragana, romaji, hanviet, meaning, word_type, level, example_jp, example_vi, note, updated_at, deleted)
                     VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12, ?13)",
                    params![
                        cv.id,
                        cv.kanji,
                        cv.hiragana,
                        cv.romaji,
                        cv.hanviet,
                        cv.meaning,
                        cv.word_type,
                        cv.level,
                        cv.example_jp,
                        cv.example_vi,
                        cv.note,
                        cv.updated_at,
                        if cv.deleted { 1 } else { 0 },
                    ],
                )?;
                if cv.deleted {
                    tx.execute(
                        "DELETE FROM vocab WHERE id = ?1 AND lesson = 0",
                        params![cv.id],
                    )?;
                    tx.execute("DELETE FROM vocab_fts WHERE id = ?1", params![cv.id])?;
                } else {
                    self.upsert_custom_into_vocab(
                        &tx,
                        &cv.id,
                        &cv.kanji,
                        &cv.hiragana,
                        &cv.romaji,
                        &cv.hanviet,
                        &cv.meaning,
                        &cv.word_type,
                        &cv.level,
                        &cv.example_jp,
                        &cv.example_vi,
                        &cv.note,
                    )?;
                }
                changed += 1;
            }
        }

        for n in user_notes {
            let local_ts: Option<i64> = tx
                .query_row(
                    "SELECT updated_at FROM user_notes WHERE vocab_id = ?1",
                    params![n.vocab_id],
                    |r| r.get(0),
                )
                .optional()?;
            if local_ts.map(|t| n.updated_at > t).unwrap_or(true) {
                tx.execute(
                    "INSERT OR REPLACE INTO user_notes (vocab_id, note, updated_at) VALUES (?1, ?2, ?3)",
                    params![n.vocab_id, n.note, n.updated_at],
                )?;
                changed += 1;
            }
        }

        tx.commit()?;
        Ok(changed)
    }
}

fn map_dict_row(r: &rusqlite::Row<'_>) -> rusqlite::Result<DictEntry> {
    Ok(DictEntry {
        id: r.get(0)?,
        kanji: r.get(1)?,
        hiragana: r.get(2)?,
        romaji: r.get(3)?,
        hanviet: r.get(4)?,
        meaning_vi: r.get(5)?,
        meaning_en: r.get(6)?,
        word_type: r.get(7)?,
        pos_tags: r.get(8)?,
        level: r.get(9)?,
        pitch_accent: r.get(10)?,
        gairaigo_origin: r.get(11)?,
        example_jp: r.get(12)?,
        example_vi: r.get(13)?,
        vocab_id: r.get(14)?,
        freq_rank: r.get(15)?,
        is_in_srs: r.get::<_, i32>(16)? != 0,
    })
}
