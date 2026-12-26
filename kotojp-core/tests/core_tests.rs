use kotojp_core::db::{Database, LEECH_MIN_LAPSES};
use kotojp_core::fsrs::{self, MASTERED_INTERVAL_DAYS};
use kotojp_core::japanese::{
    katakana_to_hiragana, normalize_romaji, parse_furigana, strip_vietnamese_diacritics,
};
use kotojp_core::models::{ReviewRating, SrsCardRecord};
use std::collections::HashSet;
use std::time::Instant;

const VOCAB_JSON: &str = include_str!("../../data/vocab_data.json");

#[test]
fn test_diacritics_romaji_and_katakana_folding() {
    // NFC + NFD combining accents + uppercase macrons
    assert_eq!(strip_vietnamese_diacritics("Bầu cử"), "bau cu");
    assert_eq!(strip_vietnamese_diacritics("Đoàn結"), "doan結");
    let nfd = "e\u{0302}\u{0301}"; // ế decomposed
    assert_eq!(strip_vietnamese_diacritics(nfd), "e");
    assert_eq!(normalize_romaji("TŌKYŌ"), "tokyo");
    assert_eq!(normalize_romaji("Toukyou"), "tokyo");
    assert_eq!(normalize_romaji("ū"), "u");
    assert_eq!(katakana_to_hiragana("センキョ"), "せんきょ");
}

#[test]
fn test_furigana_okurigana_and_brackets() {
    let segs = parse_furigana("貼ります", "はります");
    assert_eq!(segs.len(), 2);
    assert_eq!(segs[0].base, "貼");
    assert_eq!(segs[0].ruby.as_deref(), Some("は"));
    assert_eq!(segs[1].base, "ります");
    assert_eq!(segs[1].ruby, None);

    // Internal okurigana
    let food = parse_furigana("食べ物", "たべもの");
    assert_eq!(food.len(), 3);
    assert_eq!(food[0].base, "食");
    assert_eq!(food[0].ruby.as_deref(), Some("た"));
    assert_eq!(food[1].base, "べ");
    assert_eq!(food[1].ruby, None);
    assert_eq!(food[2].base, "物");
    assert_eq!(food[2].ruby.as_deref(), Some("もの"));

    // Bracket annotation
    let law = parse_furigana("法律（を）", "ほうりつ");
    assert!(law.iter().any(|s| s.ruby.as_deref() == Some("ほうりつ")));
}

#[test]
fn test_fsrs_v5_scheduling_and_edge_cases() {
    let new_card = SrsCardRecord {
        vocab_id: "vocab_18_01".into(),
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
    };

    let now = 1_700_000_000i64;
    let preview = fsrs::preview_schedule(&new_card, now);
    assert!(!preview.again_label.is_empty());
    assert!(preview.easy_days >= preview.good_days);

    // First Good moves to Review, NOT mastered immediately (< 14 days).
    let after_good = fsrs::schedule_review(&new_card, ReviewRating::Good, now, now * 1000);
    assert_eq!(after_good.state, 2);
    assert!(after_good.scheduled_days >= 1);
    assert!(
        after_good.scheduled_days < MASTERED_INTERVAL_DAYS && !after_good.is_mastered,
        "new card should not be mastered after a single Good review"
    );

    // Again on Review card uses prior D and increments lapses.
    let later = now + after_good.scheduled_days as i64 * 86_400;
    let after_again = fsrs::schedule_review(&after_good, ReviewRating::Again, later, later * 1000);
    assert_eq!(after_again.state, 3);
    assert_eq!(after_again.lapses, 1);

    // Overflow guard on synced card with i32::MAX scheduled_days
    let mut extreme = after_good.clone();
    extreme.scheduled_days = i32::MAX;
    let after_easy = fsrs::schedule_review(&extreme, ReviewRating::Easy, later, later * 1000);
    assert!(after_easy.scheduled_days <= 36500);

    // Interval rounding for months
    assert_eq!(fsrs::format_interval_vi(59 * 86_400), "2 tháng");
    assert_eq!(fsrs::format_interval_vi(30 * 86_400), "1 tháng");
}

#[test]
fn test_vocab_import_all_807_and_search_ranking() {
    let db = Database::open(":memory:").expect("open in-memory db");
    let count = db.import_vocab_json(VOCAB_JSON).expect("import 807 vocab");
    assert_eq!(count, 807);
    assert_eq!(db.vocab_count().unwrap(), 807);

    let all = db.search_vocab("", -1, 0, 1000).unwrap();
    assert_eq!(all.len(), 807);

    let lessons = db.get_lesson_summaries(None).unwrap();
    assert_eq!(lessons.len(), 20);

    let t0 = Instant::now();
    let res_romaji = db.search_vocab("senkyo", -1, 0, 20).unwrap();
    let dt = t0.elapsed();
    assert!(!res_romaji.is_empty());
    assert_eq!(res_romaji[0].kanji, "選挙");
    assert!(dt.as_millis() < 50, "search took too long: {:?}", dt);

    // Katakana query matches Hiragana entry
    let res_kata = db.search_vocab("センキョ", -1, 0, 20).unwrap();
    assert!(!res_kata.is_empty());
    assert_eq!(res_kata[0].kanji, "選挙");

    // Accent-stripped Vietnamese search
    let res_vi = db.search_vocab("bau cu", -1, 0, 20).unwrap();
    assert!(!res_vi.is_empty());

    // Escaped LIKE wildcards match only literal characters (not all 807 rows!)
    let pct_hits = db.search_vocab("%", -1, 0, 100).unwrap();
    assert!(
        pct_hits.len() < 10,
        "unescaped % wildcard matched too many rows: {}",
        pct_hits.len()
    );
    assert!(db.search_vocab("%%%", -1, 0, 20).unwrap().is_empty());
    assert!(db.search_vocab("_", -1, 0, 20).unwrap().is_empty());
}

#[test]
fn test_toggle_mastered_and_lesson_practice_cards() {
    let db = Database::open(":memory:").unwrap();
    db.import_vocab_json(VOCAB_JSON).unwrap();

    // Master sets valid SRS state
    let m = db.toggle_mastered("vocab_18_01").unwrap();
    assert!(m);
    let v = db.get_vocab_by_id("vocab_18_01").unwrap().unwrap();
    assert!(v.is_mastered);
    assert!(v.stability >= 21.0);
    assert!(v.difficulty > 0.0);
    assert!(v.reps >= 1);

    // Unmaster cleanly resets to New so card re-enters queue
    let m2 = db.toggle_mastered("vocab_18_01").unwrap();
    assert!(!m2);
    let v2 = db.get_vocab_by_id("vocab_18_01").unwrap().unwrap();
    assert!(!v2.is_mastered);
    assert_eq!(v2.due_at, 0);

    // Free practice returns cards even if all are mastered
    let lesson1_cards = db.search_vocab("", 1, 0, 200).unwrap();
    for c in &lesson1_cards {
        db.toggle_mastered(&c.id).unwrap();
    }
    assert!(db.get_due_cards(1, 20, 40, None).unwrap().is_empty());
    let practice = db.get_lesson_practice_cards(1, 20, None).unwrap();
    assert!(!practice.is_empty());
}

#[test]
fn test_unlimited_streak_and_zero_log_retention() {
    let mut db = Database::open(":memory:").unwrap();
    db.import_vocab_json(VOCAB_JSON).unwrap();

    // With 0 review logs, retention rate must be 0.0 (not 100.0)
    let stats0 = db.get_dashboard_stats(Some(1_700_000_000)).unwrap();
    assert_eq!(stats0.retention_rate, 0.0);
    assert_eq!(stats0.streak_days, 0);
    assert_eq!(stats0.heatmap_30d.len(), 30);

    // Seed 45 consecutive days of reviews to verify streak is NOT truncated at 35
    let base_now = 1_700_000_000i64;
    for day_offset in 0..45 {
        let ts = base_now - day_offset * 86_400;
        db.submit_review("vocab_18_01", ReviewRating::Good, 1200, Some(ts))
            .unwrap();
    }
    let stats = db.get_dashboard_stats(Some(base_now)).unwrap();
    assert_eq!(stats.streak_days, 45);
    assert_eq!(stats.retention_rate, 100.0);
}

#[test]
fn test_quiz_all_modes_unique_options_and_no_blank_leak() {
    let db = Database::open(":memory:").unwrap();
    db.import_vocab_json(VOCAB_JSON).unwrap();

    for mode in ["meaning", "reading", "listening", "fill_blank"] {
        let qs = db.generate_quiz(-1, mode, 15).unwrap();
        assert!(!qs.is_empty(), "quiz mode {} should return questions", mode);
        for q in &qs {
            assert_eq!(q.options.len(), 4);
            let uniq: HashSet<&String> = q.options.iter().collect();
            assert_eq!(uniq.len(), 4, "duplicate options in mode {}: {:?}", mode, q);
            assert_eq!(q.options[q.correct_index as usize], q.correct_answer);
            if mode == "fill_blank" {
                assert!(
                    q.prompt.contains("（＿＿＿）"),
                    "fill_blank leaked unblanked sentence: {}",
                    q.prompt
                );
            }
        }
    }
}

#[test]
fn test_backup_merge_preserves_favorite_and_srs() {
    let mut db_pc = Database::open(":memory:").unwrap();
    let db_mobile = Database::open(":memory:").unwrap();
    db_pc.import_vocab_json(VOCAB_JSON).unwrap();
    db_mobile.import_vocab_json(VOCAB_JSON).unwrap();

    // PC reviews card 5 times
    let mut ts = 1_700_000_000i64;
    for _ in 0..5 {
        db_pc
            .submit_review("vocab_18_01", ReviewRating::Good, 1500, Some(ts))
            .unwrap();
        ts += 86_400;
    }

    // Mobile only toggles favorite (state=0, reps=0, newer updated_at!)
    db_mobile.toggle_favorite("vocab_18_01").unwrap();
    let mobile_json = db_mobile.export_backup_json().unwrap();

    // Import mobile backup into PC: PC MUST keep reps=5 AND gain is_favorite=true!
    let res = db_pc.import_backup_json(&mobile_json).unwrap();
    assert!(res.cards_updated >= 1);
    let merged = db_pc.get_vocab_by_id("vocab_18_01").unwrap().unwrap();
    assert_eq!(merged.reps, 5, "favorite toggle must NOT wipe SRS reps!");
    assert!(merged.is_favorite, "favorite flag must be merged!");

    // Verify leech threshold constant is respected
    let mut leech_ts = 1_700_000_000i64;
    for _ in 0..LEECH_MIN_LAPSES {
        db_pc
            .submit_review("vocab_18_02", ReviewRating::Good, 1000, Some(leech_ts))
            .unwrap();
        leech_ts += 86_400 * 5;
        db_pc
            .submit_review("vocab_18_02", ReviewRating::Again, 1000, Some(leech_ts))
            .unwrap();
        leech_ts += 86_400;
    }
    let leeches = db_pc.get_leech_words(10).unwrap();
    assert!(leeches.iter().any(|w| w.id == "vocab_18_02"));
}

#[test]
fn test_legacy_progress_migration() {
    let db = Database::open(":memory:").unwrap();
    db.import_vocab_json(VOCAB_JSON).unwrap();

    let legacy = r#"{"favorites":["vocab_18_01"],"mastered":["vocab_18_02","vocab_18_03"]}"#;
    let n = db.import_legacy_progress_json(legacy).unwrap();
    assert!(n >= 3);
    assert!(
        db.get_vocab_by_id("vocab_18_01")
            .unwrap()
            .unwrap()
            .is_favorite
    );
    assert!(
        db.get_vocab_by_id("vocab_18_02")
            .unwrap()
            .unwrap()
            .is_mastered
    );
}

#[test]
fn test_dataset_10_of_10_quality_invariants() {
    let db = Database::open(":memory:").unwrap();
    let count = db.import_vocab_json(VOCAB_JSON).unwrap();
    assert_eq!(count, 807);

    let lessons = db.get_lesson_summaries(None).unwrap();
    assert_eq!(lessons.len(), 20);
    for (idx, l) in lessons.iter().enumerate() {
        assert_eq!(
            l.lesson,
            (idx + 1) as i32,
            "lessons must be sequential 1..=20"
        );
        assert!(
            !l.title.starts_with("Bài "),
            "lesson title must not repeat 'Bài ' prefix: {}",
            l.title
        );
        assert!(l.total >= 20, "lesson {} too small: {}", l.lesson, l.total);
    }

    let all = db.search_vocab("", -1, 0, 1000).unwrap();
    let mut kanjis = HashSet::new();
    for w in &all {
        assert_eq!(w.level, "N3", "non-N3 word found: {}", w.id);
        assert!(
            kanjis.insert(w.kanji.clone()),
            "duplicate kanji found: {} ({})",
            w.kanji,
            w.id
        );
        assert!(
            !w.example_jp.trim().is_empty(),
            "empty example_jp: {}",
            w.id
        );
        assert!(
            !w.example_romaji.trim().is_empty(),
            "empty example_romaji: {}",
            w.id
        );
        assert!(
            !w.example_vi.trim().is_empty(),
            "empty example_vi: {}",
            w.id
        );
        assert!(!w.note.trim().is_empty(), "empty note: {}", w.id);
        assert!(
            !w.example_jp.contains(" của "),
            "Vietnamese text leaked in example_jp: {}",
            w.id
        );
    }
}

#[test]
fn test_flashcard_undo_restores_card_and_removes_log() {
    let mut db = Database::open(":memory:").unwrap();
    db.import_vocab_json(VOCAB_JSON).unwrap();
    let now = 1_700_000_000i64;

    assert!(!db.can_undo_review());
    db.submit_review("vocab_18_01", ReviewRating::Good, 1000, Some(now))
        .unwrap();
    assert!(db.can_undo_review());
    assert_eq!(db.get_dashboard_stats(Some(now)).unwrap().reviewed_today, 1);

    // Toggle favorite after rating — undo must preserve favorite!
    db.toggle_favorite("vocab_18_01").unwrap();

    let undone = db.undo_last_review().unwrap();
    assert_eq!(undone.as_deref(), Some("vocab_18_01"));
    assert!(!db.can_undo_review());
    assert_eq!(db.get_dashboard_stats(Some(now)).unwrap().reviewed_today, 0);

    let after = db.get_vocab_by_id("vocab_18_01").unwrap().unwrap();
    assert_eq!(after.reps, 0);
    assert_eq!(after.due_at, 0);
    assert!(after.is_favorite, "undo must preserve favorite toggle");
}

#[test]
fn test_quiz_answer_updates_daily_progress_and_srs() {
    let mut db = Database::open(":memory:").unwrap();
    db.import_vocab_json(VOCAB_JSON).unwrap();
    let now = 1_700_000_000i64;

    let card = db
        .submit_quiz_answer("vocab_18_01", true, 1800, Some(now))
        .unwrap();
    assert_eq!(card.reps, 1);
    assert!(
        !db.can_undo_review(),
        "quiz must not affect flashcard undo stack"
    );

    let stats = db.get_dashboard_stats(Some(now)).unwrap();
    assert_eq!(stats.reviewed_today, 1);
    assert_eq!(stats.streak_days, 1);
    assert_eq!(stats.retention_rate, 100.0);
}

#[test]
fn test_backup_merge_syncs_unfavorite_with_timestamp() {
    let mut db_a = Database::open(":memory:").unwrap();
    let db_b = Database::open(":memory:").unwrap();
    db_a.import_vocab_json(VOCAB_JSON).unwrap();
    db_b.import_vocab_json(VOCAB_JSON).unwrap();

    // Device A favorites first
    db_a.toggle_favorite("vocab_18_01").unwrap();
    let snap_a = db_a.export_backup_json().unwrap();
    let mut db_b_mut = db_b;
    db_b_mut.import_backup_json(&snap_a).unwrap();
    assert!(
        db_b_mut
            .get_vocab_by_id("vocab_18_01")
            .unwrap()
            .unwrap()
            .is_favorite
    );

    // Wait briefly so favorite_updated_at on B is strictly newer, then unfavorite
    std::thread::sleep(std::time::Duration::from_millis(15));
    db_b_mut.toggle_favorite("vocab_18_01").unwrap();
    let snap_b = db_b_mut.export_backup_json().unwrap();

    db_a.import_backup_json(&snap_b).unwrap();
    assert!(
        !db_a
            .get_vocab_by_id("vocab_18_01")
            .unwrap()
            .unwrap()
            .is_favorite,
        "newer unfavorite timestamp must propagate across devices"
    );
}

#[test]
fn test_v2_to_v3_sqlite_migration_preserves_user_data() {
    let tmp_path = std::env::temp_dir().join(format!("kotojp_v2_mig_{}.db", std::process::id()));
    let _ = std::fs::remove_file(&tmp_path);

    // 1. Seed a legacy v2.8 SQLite database with old tables (kanji, confusable_pairs, pitch_accent, furigana_json)
    //    plus user progress in srs_cards, review_logs, and app_settings.
    {
        let conn = rusqlite::Connection::open(&tmp_path).expect("create v2 db");
        conn.execute_batch(
            "CREATE TABLE vocab (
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
            CREATE TABLE kanji (kanji TEXT PRIMARY KEY, hanviet TEXT NOT NULL);
            CREATE TABLE confusable_pairs (id TEXT PRIMARY KEY, title TEXT NOT NULL);
            CREATE TABLE srs_cards (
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
            CREATE TABLE review_logs (
                id TEXT PRIMARY KEY,
                vocab_id TEXT NOT NULL,
                rating INTEGER NOT NULL,
                state_before INTEGER NOT NULL,
                elapsed_days INTEGER NOT NULL,
                scheduled_days INTEGER NOT NULL,
                reviewed_at INTEGER NOT NULL,
                duration_ms INTEGER NOT NULL DEFAULT 0
            );
            CREATE TABLE app_settings (
                key TEXT PRIMARY KEY,
                value TEXT NOT NULL,
                updated_at INTEGER NOT NULL DEFAULT 0
            );
            INSERT INTO srs_cards VALUES ('vocab_18_01', 2, 18.5, 4.2, 5, 16, 4, 1, 1800000000, 1700000000, 1, 1, 1700000000000);
            INSERT INTO review_logs VALUES ('log_1', 'vocab_18_01', 3, 2, 5, 16, 1700000000, 1500);
            INSERT INTO app_settings VALUES ('daily_goal', '30', 1700000000000);",
        )
        .expect("seed v2 schema");
    }

    // 2. Open with v3.0.0 Database::open and upgrade vocabulary to 807 words.
    {
        let db = Database::open(&tmp_path.to_string_lossy()).expect("open upgraded db");
        let n = db.import_vocab_json(VOCAB_JSON).expect("upgrade vocab");
        assert_eq!(n, 807);

        let card = db.get_vocab_by_id("vocab_18_01").unwrap().unwrap();
        assert_eq!(card.reps, 4, "v2.x reps lost during migration");
        assert_eq!(card.lapses, 1, "v2.x lapses lost during migration");
        assert!(card.is_favorite, "v2.x favorite lost during migration");
        assert!(card.is_mastered, "v2.x mastered lost during migration");
        assert_eq!(
            db.get_setting("daily_goal").unwrap().as_deref(),
            Some("30"),
            "v2.x setting lost during migration"
        );
        let stats = db.get_dashboard_stats(Some(1_700_000_000)).unwrap();
        assert_eq!(
            stats.reviewed_today, 1,
            "v2.x review log lost during migration"
        );
    }

    let _ = std::fs::remove_file(&tmp_path);
    let _ = std::fs::remove_file(format!("{}-wal", tmp_path.display()));
    let _ = std::fs::remove_file(format!("{}-shm", tmp_path.display()));
}

const DICT_GZ: &[u8] = include_bytes!("../../data/dict_core.json.gz");
const KANJI_GZ: &[u8] = include_bytes!("../../data/kanji_joyo.json.gz");

#[test]
fn test_romaji_ime_and_deinflection() {
    use kotojp_core::deinflect::deinflect;
    use kotojp_core::romaji::romaji_to_hiragana;

    assert_eq!(romaji_to_hiragana("senkyo"), "せんきょ");
    assert_eq!(romaji_to_hiragana("tabenakatta"), "たべなかった");
    assert_eq!(romaji_to_hiragana("gakkou"), "がっこう");
    assert_eq!(romaji_to_hiragana("chotto"), "ちょっと");
    assert_eq!(romaji_to_hiragana("konnichiwa"), "こんにちわ");

    let d1 = deinflect("食べなかった");
    assert!(d1.iter().any(|c| c.base_form == "食べる"), "d1={d1:?}");
    let d2 = deinflect("たべなかった");
    assert!(d2.iter().any(|c| c.base_form == "たべる"), "d2={d2:?}");
    let d3 = deinflect("行った");
    assert!(d3.iter().any(|c| c.base_form == "行く"), "d3={d3:?}");
    let d4 = deinflect("飲みます");
    assert!(d4.iter().any(|c| c.base_form == "飲む"), "d4={d4:?}");
    let d5 = deinflect("よかった");
    assert!(d5.iter().any(|c| c.base_form == "いい"), "d5={d5:?}");
}

#[test]
fn test_conjugation_tables() {
    use kotojp_core::conjugate::conjugate_word;

    let v1 = conjugate_word("食べる", "たべる", "v1");
    assert_eq!(v1.len(), 10);
    assert!(v1.iter().any(|r| r.japanese == "食べます"));
    assert!(v1.iter().any(|r| r.japanese == "食べない"));
    assert!(v1.iter().any(|r| r.japanese == "食べて"));

    let v5 = conjugate_word("書く", "かく", "v5k");
    assert_eq!(v5.len(), 10);
    assert!(v5.iter().any(|r| r.japanese == "書いて"));

    let adj = conjugate_word("高い", "たかい", "adj-i");
    assert_eq!(adj.len(), 6);
    assert!(adj.iter().any(|r| r.japanese == "高くない"));
}

#[test]
fn test_sync_crypto_roundtrip_and_tamper_rejection() {
    use kotojp_core::sync;
    let key = [42u8; 32];
    let payload = r#"{"cards":[],"note":"Xin chào 日本語"}"#;
    let enc = sync::encrypt_sync_payload(payload, &key).expect("encrypt");
    let dec = sync::decrypt_sync_payload(&enc, &key).expect("decrypt");
    assert_eq!(dec, payload);

    let mut tampered = enc.clone();
    let last = tampered.len() - 1;
    tampered[last] ^= 0xFF;
    assert!(sync::decrypt_sync_payload(&tampered, &key).is_err());

    let wrong_key = [7u8; 32];
    assert!(sync::decrypt_sync_payload(&enc, &wrong_key).is_err());
}

#[test]
fn test_extended_dict_kanji_mining_notes_and_forecast() {
    let mut db = Database::open(":memory:").unwrap();
    db.import_vocab_json(VOCAB_JSON).unwrap();
    let dc = db.import_dictionary_pack_gzip(DICT_GZ).unwrap();
    let kc = db.import_kanji_pack_gzip(KANJI_GZ).unwrap();
    assert!(dc >= 10_000, "expected >= 10k dict entries, got {dc}");
    assert_eq!(kc, 2136, "expected 2136 Joyo Kanji, got {kc}");

    // Latin deinflection query!
    let res = db.quick_lookup("tabenakatta", 0, 20, 0).unwrap();
    assert!(
        res.entries.iter().any(|e| e.kanji == "食べる"),
        "expected 食べる for 'tabenakatta', got {:?}",
        res.entries
            .iter()
            .map(|e| &e.kanji)
            .take(5)
            .collect::<Vec<_>>()
    );
    assert!(!res.deinflections.is_empty());

    // English & Vietnamese search
    let eng = db.quick_lookup("water", 0, 20, 0).unwrap();
    assert!(eng.entries.iter().any(|e| e.kanji == "水"));
    let vi = db.quick_lookup("bau cu", 0, 20, 0).unwrap();
    assert!(vi.entries.iter().any(|e| e.kanji == "選挙"));

    // Kanji breakdown + compounds
    let kinfo = db.lookup_kanji_breakdown("選挙").unwrap();
    assert_eq!(kinfo.len(), 2);
    assert_eq!(kinfo[0].character, "選");
    let comps = db.find_kanji_compounds("選", 10).unwrap();
    assert!(!comps.is_empty());

    // Mine an extended dictionary word into SRS (lesson = 0)
    let ext_word = db
        .quick_lookup("猫", 2, 10, 0)
        .unwrap()
        .entries
        .into_iter()
        .next()
        .expect("find extended word 猫");
    let mined = db.mine_dict_entry_to_srs(&ext_word.id).unwrap();
    assert_eq!(mined.lesson, 0);
    assert_eq!(db.custom_vocab_count().unwrap(), 1);
    assert_eq!(db.get_lesson_summaries(None).unwrap().len(), 20);

    // Personal note + search history
    db.set_user_note(&mined.id, "Mèo kêu meo meo").unwrap();
    assert_eq!(db.get_user_note(&mined.id).unwrap(), "Mèo kêu meo meo");
    db.record_search_history("tabenakatta").unwrap();
    assert_eq!(db.get_search_history(5).unwrap()[0], "tabenakatta");

    // 2-way backup merge preserves custom mined vocab + user notes
    let backup = db.export_backup_json().unwrap();
    let mut db2 = Database::open(":memory:").unwrap();
    db2.import_vocab_json(VOCAB_JSON).unwrap();
    db2.import_backup_json(&backup).unwrap();
    assert_eq!(db2.custom_vocab_count().unwrap(), 1);
    assert_eq!(db2.get_user_note(&mined.id).unwrap(), "Mèo kêu meo meo");

    // Forecast & maturity stats
    let _ = db
        .submit_review("vocab_18_01", ReviewRating::Good, 1000, None)
        .unwrap();
    let fc = db.get_review_forecast(14).unwrap();
    assert_eq!(fc.len(), 14);
    let mat = db.get_card_maturity_stats().unwrap();
    assert_eq!(
        mat.new_count + mat.learning_count + mat.young_count + mat.mature_count,
        808
    );
    // Higher retention target yields shorter or equal interval
    let i85 = fsrs::next_interval_with_retention(10.0, 0.85);
    let i95 = fsrs::next_interval_with_retention(10.0, 0.95);
    assert!(i95 <= i85, "expected i95({i95}) <= i85({i85})");
}
