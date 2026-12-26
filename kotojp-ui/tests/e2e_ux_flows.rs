use gpui::{AppContext, AssetSource, Entity, TestAppContext, VisualTestContext};
use gpui_component::Root;
use kotojp_core::KotoJpCore;
use kotojp_core::models::ReviewRating;
use kotojp_ui::platform::{UpdateAvailableInfo, UpdateProgressInfo};
use kotojp_ui::theme::{KotoTheme, dark_hex, light_hex};
use kotojp_ui::{
    AppTab, KotoAppView, KotoAssets, MockPlatformBridge, MockPlatformState, PlatformEvent,
    PracticeSubMode, ThemeMode, UpdatePhase, contrast_ratio, register_fonts,
};
use std::sync::Arc;

const VOCAB_JSON: &str = include_str!("../../data/vocab_data.json");
const DICT_GZ: &[u8] = include_bytes!("../../data/dict_core.json.gz");
const KANJI_GZ: &[u8] = include_bytes!("../../data/kanji_joyo.json.gz");

fn setup_core() -> Arc<KotoJpCore> {
    let core = Arc::new(KotoJpCore::open(":memory:".into()).expect("open in-memory core"));
    let count = core
        .import_vocab_json(VOCAB_JSON.into())
        .expect("import vocab");
    assert_eq!(count, 807);
    let dc = core
        .import_dictionary_pack_gzip(DICT_GZ.to_vec())
        .expect("import dict");
    assert!(dc >= 10_000);
    let kc = core
        .import_kanji_pack_gzip(KANJI_GZ.to_vec())
        .expect("import kanji");
    assert_eq!(kc, 2136);
    core
}

fn mount_app(
    cx: &mut TestAppContext,
    core: Arc<KotoJpCore>,
) -> (
    Entity<KotoAppView>,
    &mut VisualTestContext,
    MockPlatformState,
) {
    let mock_state = MockPlatformState::new();
    let bridge = MockPlatformBridge::new(mock_state.clone());

    cx.update(|cx| {
        gpui_component::init(cx);
        register_fonts(cx);
    });

    let mut view_handle: Option<Entity<KotoAppView>> = None;
    let (_root, vcx) = cx.add_window_view(|window, cx| {
        let view = cx.new(|cx| KotoAppView::new(core.clone(), Box::new(bridge), false, window, cx));
        view_handle = Some(view.clone());
        Root::new(view, window, cx)
    });
    let view = view_handle.expect("KotoAppView handle");
    vcx.run_until_parked();
    (view, vcx, mock_state)
}

#[gpui::test]
fn flow_01_onboarding_and_stats_daily_goal(cx: &mut TestAppContext) {
    let (view, vcx, _) = mount_app(cx, setup_core());

    view.read_with(vcx, |v, _| {
        assert!(!v.state.onboarding_done);
        assert_eq!(v.state.daily_goal, 20);
        assert_eq!(v.state.stats.total_vocab, 807);
        assert_eq!(v.state.stats.total_lessons, 20);
        assert_eq!(v.state.stats.retention_rate, 0.0);
    });

    view.update(vcx, |v, cx| {
        v.state.set_daily_goal(10);
        assert!(v.state.onboarding_done);
        assert_eq!(v.state.daily_goal, 10);
        assert_eq!(
            v.state
                .core
                .get_setting("daily_goal".into())
                .unwrap()
                .as_deref(),
            Some("10")
        );
        v.state.active_tab = AppTab::Stats;
        v.state.set_daily_goal(30);
        assert_eq!(v.state.daily_goal, 30);
        cx.notify();
    });
    vcx.run_until_parked();
}

#[gpui::test]
fn flow_02_dictionary_full_807_search_filters_and_reset(cx: &mut TestAppContext) {
    let (view, vcx, _) = mount_app(cx, setup_core());

    view.update(vcx, |v, cx| {
        v.state.active_tab = AppTab::Dictionary;
        assert_eq!(v.state.vocab_results.len(), 807);

        v.state.search_query = "センキョ".into();
        v.state.reload_vocab_search();
        assert!(!v.state.vocab_results.is_empty());
        assert_eq!(v.state.vocab_results[0].kanji, "選挙");

        v.state.toggle_selected_favorite();
        v.state.toggle_selected_mastered();
        assert!(v.state.selected_vocab.as_ref().unwrap().is_favorite);
        assert!(v.state.selected_vocab.as_ref().unwrap().is_mastered);

        v.state.search_query.clear();
        v.state.status_filter = 1;
        v.state.reload_vocab_search();
        assert_eq!(v.state.vocab_results.len(), 1);

        v.state.reset_dict_filters();
        assert_eq!(v.state.vocab_results.len(), 807);
        assert_eq!(v.state.status_filter, 0);
        assert_eq!(v.state.lesson_filter, -1);

        let before = v.state.show_romaji;
        v.state.toggle_show_romaji();
        assert_ne!(v.state.show_romaji, before);
        cx.notify();
    });
    vcx.run_until_parked();
}

#[gpui::test]
fn flow_03_spotlight_navigation_and_select(cx: &mut TestAppContext) {
    let (view, vcx, _) = mount_app(cx, setup_core());

    view.update(vcx, |v, cx| {
        v.state.open_spotlight();
        assert!(v.state.spotlight_open);
        assert!(!v.state.spotlight_results.is_empty());
        assert_eq!(v.state.spotlight_selected_idx, 0);

        v.state.move_spotlight_selection(1);
        assert_eq!(v.state.spotlight_selected_idx, 1);
        v.state.move_spotlight_selection(-1);
        assert_eq!(v.state.spotlight_selected_idx, 0);
        v.state.move_spotlight_selection(-1);
        assert_eq!(
            v.state.spotlight_selected_idx,
            v.state.spotlight_results.len() - 1
        );

        let chosen = v.state.spotlight_results[0].clone();
        v.state.select_spotlight_entry(chosen.clone());
        assert!(!v.state.spotlight_open);
        assert_eq!(v.state.active_tab, AppTab::Dictionary);
        assert_eq!(v.state.selected_dict_entry.as_ref().unwrap().id, chosen.id);
        cx.notify();
    });
    vcx.run_until_parked();
}

#[gpui::test]
fn flow_04_flashcard_flip_tts_rating_and_lesson_fallback(cx: &mut TestAppContext) {
    let (view, vcx, mock) = mount_app(cx, setup_core());

    view.update(vcx, |v, cx| {
        v.state.active_tab = AppTab::Practice;
        v.state.practice_mode = PracticeSubMode::Flashcard;
        assert!(!v.state.fc_flipped);

        v.state.flip_flashcard(v.platform.as_ref());
        assert!(v.state.fc_flipped);
        assert!(!mock.spoken_calls().is_empty());

        v.state.toggle_current_fc_favorite();
        assert!(v.state.fc_queue[v.state.fc_index].is_favorite);
        v.state.shuffle_flashcards();
        assert!(!v.state.fc_flipped);

        v.state.submit_flashcard_rating(ReviewRating::Good);
        assert_eq!(v.state.fc_index, 1);
        assert_eq!(v.state.fc_session_total, 1);
        assert_eq!(v.state.stats.reviewed_today, 1);
        assert!(v.state.can_undo_fc);

        // Undo reverts rating, index, session accuracy, and daily stats
        v.state.undo_flashcard();
        assert_eq!(v.state.fc_index, 0);
        assert_eq!(v.state.fc_session_total, 0);
        assert_eq!(v.state.fc_session_correct, 0);
        assert_eq!(v.state.stats.reviewed_today, 0);
        assert!(v.state.fc_flipped);
        assert!(!v.state.can_undo_fc);

        // Re-rate and continue
        v.state.submit_flashcard_rating(ReviewRating::Good);
        assert_eq!(v.state.stats.reviewed_today, 1);

        let l1 = v.state.core.search_vocab(String::new(), 1, 0, 200).unwrap();
        for w in l1 {
            let _ = v.state.core.toggle_mastered(w.id);
        }
        v.state.start_lesson_practice_session(1);
        assert!(!v.state.fc_queue.is_empty());
        assert_eq!(v.state.active_tab, AppTab::Practice);
        cx.notify();
    });
    vcx.run_until_parked();
}

#[gpui::test]
fn flow_05_quiz_all_four_modes_and_listening_autoplay(cx: &mut TestAppContext) {
    let (view, vcx, mock) = mount_app(cx, setup_core());

    view.update(vcx, |v, cx| {
        v.state.active_tab = AppTab::Practice;
        v.state.practice_mode = PracticeSubMode::Quiz;
        let mut expected_reviewed = 0;
        for mode in ["meaning", "reading", "listening", "fill_blank"] {
            v.state.start_quiz_session(mode, Some(v.platform.as_ref()));
            assert!(!v.state.quiz_questions.is_empty(), "empty quiz for {mode}");
            if mode == "listening" {
                assert!(!mock.spoken_calls().is_empty(), "listening must auto-speak");
            }
            let correct_idx = v.state.quiz_questions[0].correct_index as usize;
            v.state.answer_quiz(correct_idx);
            expected_reviewed += 1;
            assert_eq!(v.state.quiz_score, 1);
            assert_eq!(v.state.stats.reviewed_today, expected_reviewed);
            v.state.next_quiz_question(Some(v.platform.as_ref()));
            assert_eq!(v.state.quiz_index, 1);
        }
        cx.notify();
    });
    vcx.run_until_parked();
}

#[gpui::test]
fn flow_06_backup_export_import_and_updater_events(cx: &mut TestAppContext) {
    let (view, vcx, mock) = mount_app(cx, setup_core());

    view.update(vcx, |v, cx| {
        v.state.active_tab = AppTab::Stats;
        v.state.export_backup_via(v.platform.as_ref());
        assert!(!v.state.backup_is_error);
        assert!(
            !v.state.backup_status.contains("mock_backup"),
            "backup status must not expose raw file paths"
        );
        let exported = mock.exported_payloads.lock().unwrap()[0].1.clone();
        assert!(exported.contains("\"cards\""));

        *mock.next_import_result.lock().unwrap() = Ok(Some(("test.kotojp".into(), exported)));
        v.state.import_backup_via(v.platform.as_ref());
        assert!(!v.state.backup_is_error);
        assert!(v.state.backup_status.contains("Đã khôi phục"));

        mock.push_event(PlatformEvent::UpdateCheckDone(Ok(UpdateAvailableInfo {
            current_version: "2.8.0".into(),
            latest_version: "3.0.0".into(),
            size_bytes: 12_000_000,
            release_notes: "Zen-Clean Final".into(),
            verified: true,
            up_to_date: false,
        })));
        mock.push_event(PlatformEvent::UpdateProgress(UpdateProgressInfo {
            stage: "verifying".into(),
            downloaded: 12_000_000,
            total: 12_000_000,
            percent: 100,
            message: "Đang kiểm tra chữ ký...".into(),
        }));
        for ev in v.platform.poll_events() {
            v.state.apply_platform_event(ev);
        }
        assert_eq!(v.state.update.phase, UpdatePhase::Verifying);
        assert_eq!(v.state.update.latest_version, "3.0.0");
        assert!(v.state.update.verified);
        cx.notify();
    });
    vcx.run_until_parked();
}

#[gpui::test]
fn flow_07_all_tabs_theme_toggle_wcag_and_assets(cx: &mut TestAppContext) {
    let (view, vcx, _) = mount_app(cx, setup_core());

    let assets = KotoAssets;
    for path in assets.list("").unwrap() {
        assert!(
            assets.load(&path).unwrap().is_some(),
            "missing embedded asset: {path}"
        );
    }
    assert!(assets.load("icons/app-mark.svg").unwrap().is_some());
    assert!(assets.load("icons/undo.svg").unwrap().is_some());
    assert!(assets.load("icons/quiz.svg").unwrap().is_some());
    assert!(assets.load("icons/chevron-down.svg").unwrap().is_some());
    assert!(assets.load("icons/speaker-slow.svg").unwrap().is_some());
    let app_mark_svg =
        String::from_utf8(assets.load("icons/app-mark.svg").unwrap().unwrap().to_vec()).unwrap();
    assert!(
        !app_mark_svg.contains("<rect "),
        "app-mark SVG must have transparent background for single-color GPUI tinting"
    );
    assert!(contrast_ratio(light_hex::TEXT_PRIMARY, light_hex::SURFACE) >= 7.0);
    assert!(contrast_ratio(dark_hex::TEXT_PRIMARY, dark_hex::SURFACE) >= 7.0);

    for tab in AppTab::ALL {
        view.update(vcx, |v, cx| {
            v.state.active_tab = tab;
            cx.notify();
        });
        vcx.run_until_parked();
    }

    view.update(vcx, |v, cx| {
        assert_eq!(v.state.theme_mode, ThemeMode::Light);
        v.state.toggle_theme();
        assert_eq!(v.state.theme_mode, ThemeMode::Dark);
        let _ = KotoTheme::from_mode(v.state.theme_mode);
        cx.notify();
    });
    vcx.run_until_parked();
}

#[gpui::test]
fn flow_08_quick_dictionary_deinflection_and_mine_to_srs(cx: &mut TestAppContext) {
    let (view, vcx, _) = mount_app(cx, setup_core());
    view.update(vcx, |v, cx| {
        v.state.open_quick_lookup(Some("tabenakatta".into()));
        assert!(v.state.spotlight_open);
        assert!(
            v.state
                .spotlight_results
                .iter()
                .any(|e| e.kanji == "食べる"),
            "deinflection should surface 食べる"
        );
        assert!(!v.state.spotlight_deinflections.is_empty());

        let ext = v
            .state
            .core
            .quick_lookup("猫".into(), 2, 10, 0)
            .unwrap()
            .entries
            .into_iter()
            .next()
            .expect("find extended word 猫");
        assert!(v.state.mine_entry_to_srs(&ext.id));
        assert_eq!(v.state.custom_vocab_count, 1);

        v.state.save_selected_user_note("Ghi chú test".into());
        cx.notify();
    });
    vcx.run_until_parked();
}

#[gpui::test]
fn flow_09_typing_mode_romaji_ime_and_fsrs_forecast(cx: &mut TestAppContext) {
    let (view, vcx, mock) = mount_app(cx, setup_core());
    view.update(vcx, |v, cx| {
        v.state.active_tab = AppTab::Practice;
        v.state.practice_mode = PracticeSubMode::Typing;
        let card = v.state.fc_queue[0].clone();
        v.state.update_typing_input(card.romaji.clone());
        assert!(!v.state.typing_input_kana.is_empty());
        v.state.submit_typing_answer(v.platform.as_ref());
        assert!(v.state.typing_submitted);
        assert!(!mock.spoken_calls().is_empty());
        assert_eq!(v.state.forecast_14d.len(), 14);
        assert!(
            v.state.maturity.new_count
                + v.state.maturity.learning_count
                + v.state.maturity.young_count
                + v.state.maturity.mature_count
                >= 807
        );
        v.state.set_fsrs_retention(0.95);
        assert!((v.state.fsrs_retention - 0.95).abs() < 0.001);
        cx.notify();
    });
    vcx.run_until_parked();
}

#[gpui::test]
fn flow_10_unified_brand_png_and_lan_sync_events(cx: &mut TestAppContext) {
    let (view, vcx, _) = mount_app(cx, setup_core());
    let assets = KotoAssets;
    let png = assets
        .load("icons/app-icon.png")
        .unwrap()
        .expect("app-icon.png must be embedded");
    assert_eq!(&png[..8], b"\x89PNG\r\n\x1a\n");

    view.update(vcx, |v, cx| {
        v.state.apply_platform_event(PlatformEvent::LanSyncStarted(
            kotojp_ui::platform::LanSyncSessionInfo {
                qr_modules: vec![true, false, false, true],
                qr_size: 2,
                ips: vec!["192.168.1.10".into()],
                port: 54321,
                pin: "123456".into(),
                key_b64: "MDEyMzQ1Njc4OWFiY2RlZjAxMjM0NTY3ODlhYmNkZWY".into(),
                expires_at_sec: 9999999999,
            },
        ));
        assert!(v.state.lan_sync_session.is_some());
        v.state
            .apply_platform_event(PlatformEvent::LanSyncCompleted("OK".into()));
        assert!(v.state.lan_sync_session.is_none());
        assert!(!v.state.lan_sync_is_error);
        cx.notify();
    });
    vcx.run_until_parked();
}
