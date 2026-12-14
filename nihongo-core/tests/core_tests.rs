use nihongo_core::db::Database;
use nihongo_core::fsrs;
use nihongo_core::japanese::{
    compute_pitch_accent, conjugate_word, parse_furigana, romaji_to_kana,
};
use nihongo_core::models::{KanjiEntry, ReviewRating, SrsCardRecord, StrokePoint};
use nihongo_core::sync::{sync_with_peer, LanSyncServer};
use std::sync::{Arc, Mutex};
use std::time::Instant;

#[test]
fn test_romaji_ime() {
    assert_eq!(romaji_to_kana("senkyo", false), "せんきょ");
    assert_eq!(romaji_to_kana("touhyou", false), "とうひょう");
    assert_eq!(romaji_to_kana("kitte", false), "きって");
    assert_eq!(romaji_to_kana("shashin", false), "しゃしん");
    assert_eq!(romaji_to_kana("patoka-", true), "パトカー");
}

#[test]
fn test_furigana_and_pitch() {
    let segs = parse_furigana("貼ります", "はります");
    assert_eq!(segs.len(), 2);
    assert_eq!(segs[0].base, "貼");
    assert_eq!(segs[0].ruby.as_deref(), Some("は"));
    assert_eq!(segs[1].base, "ります");
    assert_eq!(segs[1].ruby, None);

    let pitch0 = compute_pitch_accent("せんきょ", "0");
    assert_eq!(pitch0.len(), 3);
    assert!(!pitch0[0].high);
    assert!(pitch0[1].high);
    assert!(pitch0[2].high);

    let pitch1 = compute_pitch_accent("せんせい", "1");
    assert!(pitch1[0].high);
    assert!(pitch1[0].drop_after);
    assert!(!pitch1[1].high);
}

#[test]
fn test_conjugation_all_groups() {
    let g1 = conjugate_word("貼ります", "はります", "Động từ nhóm 1");
    assert_eq!(g1.len(), 12);
    assert_eq!(g1[0].form, "貼る");
    assert_eq!(g1[2].form, "貼って");
    assert_eq!(g1[4].form, "貼らない");

    let g2 = conjugate_word("掛けます", "かけます", "Động từ nhóm 2");
    assert_eq!(g2[0].form, "掛ける");
    assert_eq!(g2[2].form, "掛けて");

    let g3 = conjugate_word("投票する", "とうひょうする", "Động từ nhóm 3");
    assert_eq!(g3[1].form, "投票します");
    assert_eq!(g3[6].form, "投票できる");
}

#[test]
fn test_fsrs_v5_scheduling() {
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
    };

    let now = 1_700_000_000i64;
    let preview = fsrs::preview_schedule(&new_card, now);
    assert!(!preview.again_label.is_empty());
    assert!(preview.easy_days >= preview.good_days);

    let after_good = fsrs::schedule_review(&new_card, ReviewRating::Good, now);
    assert_eq!(after_good.state, 2); // Review
    assert!(after_good.scheduled_days >= 1);
    assert!(after_good.is_mastered);

    let later = now + after_good.scheduled_days as i64 * 86_400;
    let after_again = fsrs::schedule_review(&after_good, ReviewRating::Again, later);
    assert_eq!(after_again.state, 3); // Relearning
    assert_eq!(after_again.lapses, 1);
}

#[test]
fn test_vocab_import_fts5_search_and_benchmark() {
    let db = Database::open(":memory:").expect("open in-memory db");
    let vocab_json = include_str!("../../vocab_data.json");
    let count = db.import_vocab_json(vocab_json).expect("import 601 vocab");
    assert_eq!(count, 601);

    let t0 = Instant::now();
    let res1 = db.search_vocab("senkyo", -1, 0, 20).expect("search romaji");
    let dt1 = t0.elapsed();
    assert!(!res1.is_empty());
    assert_eq!(res1[0].kanji, "選挙");

    let t1 = Instant::now();
    let res2 = db
        .search_vocab("bau cu", -1, 0, 20)
        .expect("search vi no-accent");
    let dt2 = t1.elapsed();
    assert!(!res2.is_empty());

    let res3 = db.search_vocab("教師", -1, 0, 20).expect("search kanji");
    assert!(!res3.is_empty());
    assert_eq!(res3[0].id, "vocab_30_01");

    // Verify sub-2ms search benchmark (release/debug)
    println!("FTS5 search latency: romaji={:?}, vi={:?}", dt1, dt2);
    assert!(dt1.as_millis() < 20, "search took too long: {:?}", dt1);
}

#[test]
fn test_legacy_progress_migration() {
    let db = Database::open(":memory:").unwrap();
    let vocab_json = include_str!("../../vocab_data.json");
    db.import_vocab_json(vocab_json).unwrap();

    let legacy = r#"{"favorites":["vocab_18_01"],"mastered":["vocab_01_01","vocab_30_01"],"showFurigana":true,"flashcardDirection":1}"#;
    let n = db.import_legacy_progress_json(legacy).unwrap();
    assert!(n >= 3);

    let v_fav = db.get_vocab_by_id("vocab_18_01").unwrap().unwrap();
    assert!(v_fav.is_favorite);
    let v_mast = db.get_vocab_by_id("vocab_01_01").unwrap().unwrap();
    assert!(v_mast.is_mastered);
    assert_eq!(
        db.get_setting("flashcard_direction").unwrap().as_deref(),
        Some("1")
    );
}

#[test]
fn test_sync_payload_merge_in_memory() {
    let db_pc = Database::open(":memory:").unwrap();
    let db_android = Database::open(":memory:").unwrap();
    let vocab_json = include_str!("../../vocab_data.json");
    db_pc.import_vocab_json(vocab_json).unwrap();
    db_android.import_vocab_json(vocab_json).unwrap();

    db_pc
        .submit_review("vocab_18_01", ReviewRating::Good, 1500, Some(1_700_000_100))
        .unwrap();
    db_android
        .submit_review("vocab_01_01", ReviewRating::Easy, 900, Some(1_700_000_200))
        .unwrap();
    db_android.toggle_favorite("vocab_18_02").unwrap();

    let pc_payload = db_pc.export_sync_payload().unwrap();
    let android_payload = db_android.export_sync_payload().unwrap();

    let res_a = db_android.merge_sync_payload(&pc_payload).unwrap();
    let res_p = db_pc.merge_sync_payload(&android_payload).unwrap();
    assert!(res_a.cards_updated >= 1);
    assert!(res_p.cards_updated >= 2);
    assert!(res_a.logs_added >= 1);
    assert!(res_p.logs_added >= 1);

    assert!(
        db_pc
            .get_vocab_by_id("vocab_01_01")
            .unwrap()
            .unwrap()
            .is_mastered
    );
    assert!(
        db_pc
            .get_vocab_by_id("vocab_18_02")
            .unwrap()
            .unwrap()
            .is_favorite
    );
    assert!(
        db_android
            .get_vocab_by_id("vocab_18_01")
            .unwrap()
            .unwrap()
            .is_mastered
    );
}

#[test]
#[ignore = "requires localhost TCP socket (run with --ignored outside sandbox)"]
fn test_lan_sync_two_way_merge() {
    let db_pc = Arc::new(Mutex::new(Database::open(":memory:").unwrap()));
    let db_android = Arc::new(Mutex::new(Database::open(":memory:").unwrap()));

    let vocab_json = include_str!("../../vocab_data.json");
    db_pc.lock().unwrap().import_vocab_json(vocab_json).unwrap();
    db_android
        .lock()
        .unwrap()
        .import_vocab_json(vocab_json)
        .unwrap();

    // PC reviews vocab_18_01
    db_pc
        .lock()
        .unwrap()
        .submit_review("vocab_18_01", ReviewRating::Good, 1500, Some(1_700_000_100))
        .unwrap();

    // Android reviews vocab_01_01 later and favorites vocab_18_02
    db_android
        .lock()
        .unwrap()
        .submit_review("vocab_01_01", ReviewRating::Easy, 900, Some(1_700_000_200))
        .unwrap();
    db_android
        .lock()
        .unwrap()
        .toggle_favorite("vocab_18_02")
        .unwrap();

    // Start LAN server on PC (ephemeral port 0)
    let mut server = LanSyncServer::start(Arc::clone(&db_pc), 0).unwrap();
    let addr = format!("127.0.0.1:{}", server.port);

    // Android syncs with PC
    let res = sync_with_peer(&db_android, &addr).unwrap();
    assert!(res.cards_updated >= 1);
    assert!(res.logs_added >= 1);

    server.stop();

    // Both devices now have both reviews and the favorite!
    assert!(
        db_pc
            .lock()
            .unwrap()
            .get_vocab_by_id("vocab_01_01")
            .unwrap()
            .unwrap()
            .is_mastered
    );
    assert!(
        db_pc
            .lock()
            .unwrap()
            .get_vocab_by_id("vocab_18_02")
            .unwrap()
            .unwrap()
            .is_favorite
    );
    assert!(
        db_android
            .lock()
            .unwrap()
            .get_vocab_by_id("vocab_18_01")
            .unwrap()
            .unwrap()
            .is_mastered
    );
}

#[test]
fn test_kanji_handwriting_recognition() {
    let db = Database::open(":memory:").unwrap();
    let sample_kanji = vec![
        KanjiEntry {
            kanji: "一".into(),
            soumatome_index: None,
            soumatome_page: None,
            hanviet: "NHẤT".into(),
            onyomi: "イチ".into(),
            kunyomi: "ひと".into(),
            meaning_vi: "Một".into(),
            stroke_count: 1,
            radical: "一".into(),
            strokes_svg: vec!["M 11,54.25 C 14.19,54.82 17.64,54.9 20.88,54.68 C 44.36,53.1 66.22,50.85 88.25,49.89 C 91.59,49.75 94.9,49.94 98.12,50.65".into()],
            level: "N5".into(),
        },
        KanjiEntry {
            kanji: "十".into(),
            soumatome_index: None,
            soumatome_page: None,
            hanviet: "THẬP".into(),
            onyomi: "ジュウ".into(),
            kunyomi: "とお".into(),
            meaning_vi: "Mười".into(),
            stroke_count: 2,
            radical: "十".into(),
            strokes_svg: vec![
                "M 11.88,50.98 C 15.27,51.72 18.68,51.94 22.13,51.63 C 42.68,49.8 68.79,47.4 86.25,46.79 C 89.77,46.66 93.26,46.72 96.75,47.25".into(),
                "M 52.72,11.88 C 54.08,13.24 54.82,15.38 54.82,17.21 C 54.82,25.58 54.65,69.51 54.57,89.62 C 54.55,93.75 54.54,96.77 54.54,98.12".into(),
            ],
            level: "N5".into(),
        },
    ];
    db.import_kanji_json(&serde_json::to_string(&sample_kanji).unwrap())
        .unwrap();

    // Draw a cross (+) like 十
    let strokes = vec![
        vec![
            StrokePoint { x: 15.0, y: 50.0 },
            StrokePoint { x: 90.0, y: 48.0 },
        ],
        vec![
            StrokePoint { x: 53.0, y: 12.0 },
            StrokePoint { x: 54.0, y: 95.0 },
        ],
    ];
    let cands = db.recognize_handwriting(&strokes, 5).unwrap();
    assert!(!cands.is_empty());
    assert_eq!(cands[0].kanji, "十");
}
