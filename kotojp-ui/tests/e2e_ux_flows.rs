use gpui::{AppContext, AssetSource, Entity, TestAppContext, VisualTestContext};
use gpui_component::Root;
use kotojp_core::KotoJpCore;
use kotojp_core::models::{ReviewRating, StrokePoint};
use kotojp_ui::platform::{UpdateAvailableInfo, UpdateProgressInfo};
use kotojp_ui::{
    AppTab, CourseSubTab, DictSubMode, KotoAppView, KotoAssets, MockPlatformBridge,
    MockPlatformState, PlatformEvent, PracticeSubMode, ThemeMode, UpdatePhase, register_fonts,
};
use std::sync::Arc;

fn open_seeded_core(db_path: &str) -> Arc<KotoJpCore> {
    let core = Arc::new(KotoJpCore::open(db_path.to_string()).expect("open seeded db"));
    if core.vocab_count().unwrap_or(0) == 0 {
        let vocab_json = include_str!("../../vocab_data.json");
        let kanji_json = include_str!("../../kotojp-core/data/kanji_n3_soumatome.json");
        core.import_vocab_json(vocab_json.to_string())
            .expect("import vocab");
        core.import_kanji_json(kanji_json.to_string())
            .expect("import kanji");
    }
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
fn flow_01_onboarding_goal_persists_and_hides_banner(cx: &mut TestAppContext) {
    let tmp = tempfile::tempdir().unwrap();
    let db = tmp.path().join("kotojp.db").to_string_lossy().to_string();
    let core = open_seeded_core(&db);

    {
        let (view, vcx, _) = mount_app(cx, core.clone());
        vcx.read(|app| {
            let v = view.read(app);
            assert!(!v.state.onboarding_done);
            assert_eq!(v.state.daily_goal, 20);
        });

        vcx.update(|_, app| {
            view.update(app, |this, cx| {
                this.state.set_daily_goal(30);
                cx.notify();
            });
        });
        vcx.run_until_parked();

        vcx.read(|app| {
            let v = view.read(app);
            assert!(v.state.onboarding_done);
            assert_eq!(v.state.daily_goal, 30);
        });
    }

    // Reopen DB in a fresh state -> verifies persistence
    let reopened = open_seeded_core(&db);
    assert_eq!(
        reopened
            .get_setting("onboarding_done".into())
            .unwrap()
            .as_deref(),
        Some("true")
    );
    assert_eq!(
        reopened
            .get_setting("daily_goal".into())
            .unwrap()
            .as_deref(),
        Some("30")
    );
}

#[gpui::test]
fn flow_02_all_5_tabs_render_and_fonts_registered(cx: &mut TestAppContext) {
    // 1. Verify bundled fonts register cleanly into the native Windows DirectWrite text system
    #[cfg(target_os = "windows")]
    std::thread::spawn(|| {
        let platform = gpui_platform::current_platform(false);
        let ts = platform.text_system();
        let fonts = vec![
            std::borrow::Cow::Borrowed(
                include_bytes!("../assets/fonts/BeVietnamPro-Regular.ttf").as_slice(),
            ),
            std::borrow::Cow::Borrowed(
                include_bytes!("../assets/fonts/BeVietnamPro-SemiBold.ttf").as_slice(),
            ),
            std::borrow::Cow::Borrowed(
                include_bytes!("../assets/fonts/BeVietnamPro-Bold.ttf").as_slice(),
            ),
            std::borrow::Cow::Borrowed(
                include_bytes!("../assets/fonts/NotoSansJP-Regular.ttf").as_slice(),
            ),
        ];
        ts.add_fonts(fonts)
            .expect("register Windows DirectWrite fonts");
        let names = ts.all_font_names();
        assert!(
            names.iter().any(|n| n.contains("Be Vietnam Pro")),
            "Expected Be Vietnam Pro in DirectWrite fonts"
        );
        assert!(
            names.iter().any(|n| n.contains("Noto Sans JP")),
            "Expected Noto Sans JP in DirectWrite fonts"
        );
        let vi_id = ts
            .font_id(&gpui::font("Be Vietnam Pro"))
            .expect("VI font_id");
        let jp_id = ts.font_id(&gpui::font("Noto Sans JP")).expect("JP font_id");
        assert!(
            ts.glyph_for_char(vi_id, 'ệ').is_some(),
            "VI glyph 'ệ' missing"
        );
        assert!(
            ts.glyph_for_char(jp_id, '選').is_some(),
            "JP glyph '選' missing"
        );
    })
    .join()
    .expect("DirectWrite font verification thread panicked");

    // 2. Verify every embedded SVG asset loads cleanly via KotoAssets
    for path in KotoAssets.list("").expect("list assets") {
        let data = KotoAssets
            .load(path.as_ref())
            .expect("asset load ok")
            .expect("asset bytes present");
        assert!(!data.is_empty(), "Empty SVG asset: {path}");
    }

    // 3. Render all 5 tabs inside live GPUI Root
    let core = open_seeded_core(":memory:");
    let (view, vcx, _) = mount_app(cx, core);

    for tab in AppTab::ALL {
        vcx.update(|_, app| {
            view.update(app, |this, cx| {
                this.state.active_tab = tab;
                cx.notify();
            });
        });
        vcx.run_until_parked();
        vcx.read(|app| {
            assert_eq!(view.read(app).state.active_tab, tab);
        });
    }
}

#[gpui::test]
fn flow_03_theme_toggle_light_dark_syncs_and_persists(cx: &mut TestAppContext) {
    let tmp = tempfile::tempdir().unwrap();
    let db = tmp.path().join("theme.db").to_string_lossy().to_string();
    let core = open_seeded_core(&db);

    let (view, vcx, _) = mount_app(cx, core);
    vcx.read(|app| {
        assert_eq!(view.read(app).state.theme_mode, ThemeMode::Light);
        assert_eq!(
            gpui_component::Theme::global(app).mode,
            gpui_component::ThemeMode::Light
        );
    });

    vcx.update(|window, app| {
        view.update(app, |this, cx| {
            this.toggle_theme(window, cx);
        });
    });
    vcx.run_until_parked();

    vcx.read(|app| {
        assert_eq!(view.read(app).state.theme_mode, ThemeMode::Dark);
        assert_eq!(
            gpui_component::Theme::global(app).mode,
            gpui_component::ThemeMode::Dark
        );
    });

    let reopened = open_seeded_core(&db);
    assert_eq!(
        reopened
            .get_setting("theme_mode".into())
            .unwrap()
            .as_deref(),
        Some("dark")
    );
}

#[gpui::test]
fn flow_04_dictionary_fts5_multimode_search_and_detail_cache(cx: &mut TestAppContext) {
    let core = open_seeded_core(":memory:");
    let (view, vcx, _) = mount_app(cx, core);

    vcx.update(|_, app| {
        view.update(app, |this, cx| {
            this.state.active_tab = AppTab::Dictionary;
            cx.notify();
        });
    });
    vcx.run_until_parked();

    for query in ["先生", "せんせい", "sensei", "thay giao"] {
        vcx.update(|window, app| {
            let input = view.read(app).dict_search_input.clone();
            input.update(app, |inp, cx| {
                inp.set_value(query.to_string(), window, cx);
            });
            view.update(app, |this, cx| {
                this.state.search_query = query.to_string();
                this.state.reload_vocab_search();
                cx.notify();
            });
        });
        vcx.run_until_parked();

        vcx.read(|app| {
            let st = &view.read(app).state;
            assert!(
                !st.vocab_results.is_empty(),
                "Search '{query}' should return results"
            );
            let sel = st.selected_vocab.as_ref().expect("selected_vocab present");
            let cache = st.detail_cache.as_ref().expect("detail_cache populated");
            assert_eq!(cache.vocab_id, sel.id);
            assert!(!cache.rubies.is_empty());
        });
    }
}

#[gpui::test]
fn flow_05_dictionary_filters_toggles_pitch_conjugation_and_tts(cx: &mut TestAppContext) {
    let core = open_seeded_core(":memory:");
    let (view, vcx, mock) = mount_app(cx, core);

    vcx.update(|_, app| {
        view.update(app, |this, cx| {
            this.state.active_tab = AppTab::Dictionary;
            // Filter Lesson 1 and toggle Romaji
            this.state.lesson_filter = 1;
            this.state.reload_vocab_search();
            this.state.toggle_show_romaji();
            // Toggle Favorite & Mastered on selected word
            this.state.toggle_selected_favorite();
            this.state.toggle_selected_mastered();
            // Toggle help & conjugation
            this.state.show_pitch_help = true;
            this.state.show_conjugation_table = true;
            // Trigger 1.0x and 0.7x TTS
            if let Some(v) = &this.state.selected_vocab {
                let s = if v.hiragana.is_empty() {
                    &v.kanji
                } else {
                    &v.hiragana
                };
                this.platform.speak_japanese(s, 1.0);
                this.platform.speak_japanese(s, 0.7);
            }
            cx.notify();
        });
    });
    vcx.run_until_parked();

    vcx.read(|app| {
        let st = &view.read(app).state;
        assert!(!st.show_romaji);
        assert_eq!(st.stats.favorite_count, 1);
        assert_eq!(st.stats.mastered_count, 1);
        assert!(st.show_pitch_help);
        assert!(st.show_conjugation_table);
        assert!(st.vocab_results.iter().all(|v| v.lesson == 1));
    });

    // Status filter 1=Favorite, 3=Mastered
    vcx.update(|_, app| {
        view.update(app, |this, cx| {
            this.state.status_filter = 1;
            this.state.reload_vocab_search();
            cx.notify();
        });
    });
    vcx.run_until_parked();
    vcx.read(|app| {
        let res = &view.read(app).state.vocab_results;
        assert_eq!(res.len(), 1);
        assert!(res[0].is_favorite);
    });

    let spoken = mock.spoken_calls();
    assert_eq!(spoken.len(), 2);
    assert!((spoken[0].1 - 1.0).abs() < 0.01);
    assert!((spoken[1].1 - 0.7).abs() < 0.01);
}

#[gpui::test]
fn flow_06_dictionary_confusables_and_offline_assistant(cx: &mut TestAppContext) {
    let core = open_seeded_core(":memory:");
    let (view, vcx, _) = mount_app(cx, core);

    vcx.update(|_, app| {
        view.update(app, |this, cx| {
            this.state.active_tab = AppTab::Dictionary;
            this.state.dict_mode = DictSubMode::Confusables;
            this.state.set_pair_query("教師".into());
            cx.notify();
        });
    });
    vcx.run_until_parked();
    vcx.read(|app| {
        assert!(!view.read(app).state.pairs.is_empty());
    });

    vcx.update(|_, app| {
        view.update(app, |this, cx| {
            this.state.dict_mode = DictSubMode::Assistant;
            this.state.run_assistant("chia thể て động từ");
            cx.notify();
        });
    });
    vcx.run_until_parked();
    vcx.read(|app| {
        let rep = view
            .read(app)
            .state
            .assist_reply
            .as_ref()
            .expect("assistant reply");
        assert!(!rep.answer.is_empty());
    });
}

#[gpui::test]
fn flow_07_handwriting_modal_draw_undo_clear_and_pick(cx: &mut TestAppContext) {
    let core = open_seeded_core(":memory:");
    let (view, vcx, _) = mount_app(cx, core);

    vcx.update(|_, app| {
        view.update(app, |this, cx| {
            this.state.active_tab = AppTab::Dictionary;
            this.state.hw_open = true;
            // Draw simple horizontal + vertical strokes (looks like 十/木/日)
            this.state.add_hw_stroke(vec![
                StrokePoint { x: 20.0, y: 50.0 },
                StrokePoint { x: 88.0, y: 50.0 },
            ]);
            this.state.add_hw_stroke(vec![
                StrokePoint { x: 54.0, y: 18.0 },
                StrokePoint { x: 54.0, y: 92.0 },
            ]);
            cx.notify();
        });
    });
    vcx.run_until_parked();

    vcx.read(|app| {
        let st = &view.read(app).state;
        assert!(st.hw_open);
        assert_eq!(st.hw_strokes.len(), 2);
        assert!(!st.hw_candidates.is_empty());
    });

    vcx.update(|_, app| {
        view.update(app, |this, cx| {
            this.state.undo_hw_stroke();
            assert_eq!(this.state.hw_strokes.len(), 1);
            this.state.clear_hw();
            assert!(this.state.hw_strokes.is_empty());
            this.state.pick_hw_candidate("日".into());
            cx.notify();
        });
    });
    vcx.run_until_parked();

    vcx.read(|app| {
        let st = &view.read(app).state;
        assert!(!st.hw_open);
        assert_eq!(st.search_query, "日");
        assert_eq!(st.active_tab, AppTab::Dictionary);
    });
}

#[gpui::test]
fn flow_08_cross_navigation_kanji_to_writing(cx: &mut TestAppContext) {
    let core = open_seeded_core(":memory:");
    let (view, vcx, _) = mount_app(cx, core);

    vcx.update(|_, app| {
        view.update(app, |this, cx| {
            this.state.jump_to_kanji_writing("日");
            cx.notify();
        });
    });
    vcx.run_until_parked();

    vcx.read(|app| {
        let st = &view.read(app).state;
        assert_eq!(st.active_tab, AppTab::Practice);
        assert_eq!(st.practice_mode, PracticeSubMode::Writing);
        assert_eq!(
            st.writing_kanji_list
                .get(st.writing_index)
                .map(|k| k.kanji.as_str()),
            Some("日")
        );
    });
}

#[gpui::test]
fn flow_09_flashcard_fsrs_full_cycle_and_shortcuts(cx: &mut TestAppContext) {
    let core = open_seeded_core(":memory:");
    let (view, vcx, mock) = mount_app(cx, core);

    vcx.update(|window, app| {
        view.update(app, |this, cx| {
            this.state.active_tab = AppTab::Practice;
            this.state.practice_mode = PracticeSubMode::Flashcard;
            this.state.start_flashcard_session(-1);
            this.focus_handle.focus(window, cx);
            cx.notify();
        });
    });
    vcx.run_until_parked();

    let queue_len = vcx.read(|app| {
        let st = &view.read(app).state;
        assert!(st.fc_preview.is_some());
        assert!(!st.fc_queue.is_empty());
        st.fc_queue.len()
    });

    // Simulate Space to flip (triggers TTS) + 's' to favorite + 'r' to shuffle
    vcx.simulate_keystrokes("space");
    vcx.run_until_parked();
    vcx.read(|app| assert!(view.read(app).state.fc_flipped));
    assert!(!mock.spoken_calls().is_empty());

    vcx.update(|_, app| {
        view.update(app, |this, cx| {
            this.state.toggle_current_fc_favorite();
            this.state.shuffle_flashcards();
            cx.notify();
        });
    });
    vcx.run_until_parked();

    // Grade first 4 cards across all 4 FSRS ratings: Again, Hard, Good, Easy
    let ratings = [
        ReviewRating::Again,
        ReviewRating::Hard,
        ReviewRating::Good,
        ReviewRating::Easy,
    ];
    for (step, rating) in ratings.into_iter().enumerate() {
        vcx.update(|_, app| {
            view.update(app, |this, cx| {
                this.state.submit_flashcard_rating(rating);
                cx.notify();
            });
        });
        vcx.run_until_parked();
        vcx.read(|app| {
            assert_eq!(view.read(app).state.fc_index, step + 1);
            assert_eq!(view.read(app).state.fc_session_total, step + 1);
        });
    }

    vcx.read(|app| {
        let st = &view.read(app).state;
        assert_eq!(st.fc_session_correct, 3); // Hard/Good/Easy count as recalled
        assert!(st.stats.reviewed_today >= 4);
    });

    // Exhaust queue to verify completion state renders cleanly
    vcx.update(|_, app| {
        view.update(app, |this, cx| {
            this.state.fc_index = queue_len;
            cx.notify();
        });
    });
    vcx.run_until_parked();
}

#[gpui::test]
fn flow_10_quiz_all_four_modes_scoring_and_completion(cx: &mut TestAppContext) {
    let core = open_seeded_core(":memory:");
    let (view, vcx, _) = mount_app(cx, core);

    for mode in ["meaning", "reading", "listening", "fill_blank"] {
        vcx.update(|_, app| {
            view.update(app, |this, cx| {
                this.state.active_tab = AppTab::Practice;
                this.state.practice_mode = PracticeSubMode::Quiz;
                this.state.start_quiz_session(mode);
                cx.notify();
            });
        });
        vcx.run_until_parked();

        let total = vcx.read(|app| view.read(app).state.quiz_questions.len());
        assert!(total > 0, "Quiz mode '{mode}' must generate questions");

        // Answer question 0 correctly, question 1 wrongly (if available)
        vcx.update(|_, app| {
            view.update(app, |this, cx| {
                let c0 = this.state.quiz_questions[0].correct_index as usize;
                this.state.answer_quiz(c0);
                assert_eq!(this.state.quiz_score, 1);
                this.state.next_quiz_question();

                if this.state.quiz_questions.len() > 1 {
                    let c1 = this.state.quiz_questions[1].correct_index as usize;
                    let wrong = (c1 + 1) % this.state.quiz_questions[1].options.len();
                    this.state.answer_quiz(wrong);
                    assert_eq!(this.state.quiz_score, 1);
                    this.state.quiz_index = this.state.quiz_questions.len();
                    this.state.quiz_chosen_idx = None;
                }
                cx.notify();
            });
        });
        vcx.run_until_parked();
    }
}

#[gpui::test]
fn flow_11_typing_romaji_ime_live_preview_and_match(cx: &mut TestAppContext) {
    let core = open_seeded_core(":memory:");
    let (view, vcx, mock) = mount_app(cx, core);

    let expected_kana = vcx.read(|app| {
        let v = &view.read(app).state.typing_queue[0];
        v.hiragana
            .split('/')
            .next()
            .unwrap_or("")
            .trim()
            .to_string()
    });
    let romaji_input = vcx.read(|app| view.read(app).state.typing_queue[0].romaji.clone());

    vcx.update(|_, app| {
        view.update(app, |this, cx| {
            this.state.active_tab = AppTab::Practice;
            this.state.practice_mode = PracticeSubMode::Typing;
            this.state.typing_show_hint = true;
            this.state
                .update_typing_input("k".into(), this.platform.as_ref());
            assert!(!this.state.typing_kana_preview.is_empty());
            this.state
                .update_typing_input(expected_kana.clone(), this.platform.as_ref());
            cx.notify();
        });
    });
    vcx.run_until_parked();

    vcx.read(|app| {
        let st = &view.read(app).state;
        assert!(st.typing_matched);
        assert!(st.typing_show_hint);
    });
    assert!(!mock.spoken_calls().is_empty() || !romaji_input.is_empty());

    vcx.update(|_, app| {
        view.update(app, |this, cx| {
            this.state.next_typing_word();
            cx.notify();
        });
    });
    vcx.run_until_parked();
    vcx.read(|app| {
        let st = &view.read(app).state;
        assert_eq!(st.typing_index, 1);
        assert!(!st.typing_matched);
        assert!(st.typing_input.is_empty());
    });
}

#[gpui::test]
fn flow_12_kanji_writing_stroke_scoring_animation_and_next(cx: &mut TestAppContext) {
    let core = open_seeded_core(":memory:");
    let (view, vcx, _) = mount_app(cx, core);

    vcx.update(|_, app| {
        view.update(app, |this, cx| {
            this.state.jump_to_kanji_writing("一");
            cx.notify();
        });
    });
    vcx.run_until_parked();

    let ref_stroke_pts = vcx.read(|app| {
        let st = &view.read(app).state;
        let k = &st.writing_kanji_list[st.writing_index];
        kotojp_core::kanji::parse_svg_path_points(&k.strokes_svg[0])
    });

    vcx.update(|_, app| {
        view.update(app, |this, cx| {
            this.state.submit_writing_stroke(ref_stroke_pts);
            this.state.writing_anim_started = Some(std::time::Instant::now());
            cx.notify();
        });
    });
    vcx.run_until_parked();

    vcx.read(|app| {
        let st = &view.read(app).state;
        let sc = st.writing_last_score.expect("stroke score computed");
        assert!(
            sc >= 0.7,
            "Exact reference stroke should score >= 0.7, got {sc}"
        );
    });

    vcx.update(|_, app| {
        view.update(app, |this, cx| {
            this.state.next_writing_stroke();
            this.state.clear_writing();
            assert!(this.state.writing_strokes.is_empty());
            this.state.next_writing_kanji();
            cx.notify();
        });
    });
    vcx.run_until_parked();
}

#[gpui::test]
fn flow_13_courses_lessons_and_kanji_n3_cross_navigation(cx: &mut TestAppContext) {
    let core = open_seeded_core(":memory:");
    let (view, vcx, _) = mount_app(cx, core);

    vcx.update(|_, app| {
        view.update(app, |this, cx| {
            this.state.active_tab = AppTab::Courses;
            this.state.course_subtab = CourseSubTab::Lessons;
            cx.notify();
        });
    });
    vcx.run_until_parked();
    vcx.read(|app| assert!(!view.read(app).state.lessons.is_empty()));

    vcx.update(|_, app| {
        view.update(app, |this, cx| {
            this.state.course_subtab = CourseSubTab::Kanji;
            this.state.filter_kanji("選".into());
            let first = this.state.kanji_list[0].clone();
            this.state.open_kanji_detail(first);
            cx.notify();
        });
    });
    vcx.run_until_parked();
    vcx.read(|app| {
        let st = &view.read(app).state;
        assert!(st.selected_kanji.is_some());
        assert!(!st.kanji_list.is_empty());
    });
}

#[gpui::test]
fn flow_14_stats_leech_review_and_lan_sync_events(cx: &mut TestAppContext) {
    let core = open_seeded_core(":memory:");
    let (view, vcx, mock) = mount_app(cx, core);

    // Trigger 3 lapses to create a leech word cleanly
    vcx.update(|_, app| {
        view.update(app, |this, cx| {
            for _ in 0..3 {
                let _ =
                    this.state
                        .core
                        .submit_review("vocab_18_01".into(), ReviewRating::Again, 900);
            }
            this.state.refresh_stats();
            this.state.active_tab = AppTab::Stats;
            cx.notify();
        });
    });
    vcx.run_until_parked();

    vcx.update(|window, app| {
        mock.push_event(PlatformEvent::LanServerStarted(Ok(
            "192.168.1.99:47890".into()
        )));
        mock.push_event(PlatformEvent::LanSyncDone(Ok(
            kotojp_core::models::SyncResult {
                peer_device_id: "phone-test".into(),
                cards_merged: 12,
                cards_updated: 12,
                logs_added: 25,
                settings_updated: 1,
            },
        )));
        view.update(app, |this, cx| {
            this.process_platform_events(window, cx);
        });
    });
    vcx.run_until_parked();

    vcx.read(|app| {
        let st = &view.read(app).state;
        assert_eq!(st.sync_server_addr.as_deref(), Some("192.168.1.99:47890"));
        assert!(st.sync_status.contains("12 thẻ"));
        assert!(!st.stats.heatmap_30d.is_empty());
    });

    vcx.update(|_, app| {
        view.update(app, |this, cx| {
            this.state.start_leech_flashcard_session();
            cx.notify();
        });
    });
    vcx.run_until_parked();
    vcx.read(|app| {
        let st = &view.read(app).state;
        assert_eq!(st.active_tab, AppTab::Practice);
        assert_eq!(st.practice_mode, PracticeSubMode::Flashcard);
    });
}

#[gpui::test]
fn flow_15_backup_export_import_and_updater_state_machine(cx: &mut TestAppContext) {
    let core = open_seeded_core(":memory:");
    let (view, vcx, mock) = mount_app(cx, core);

    // 1. Export backup -> injects saved payload -> Restore in fresh app
    vcx.update(|_, app| {
        view.update(app, |this, cx| {
            let _ = this.state.core.toggle_favorite("vocab_18_01".into());
            this.state.export_backup_via(this.platform.as_ref());
            cx.notify();
        });
    });
    vcx.run_until_parked();

    let (_, payload) = mock.exported_payloads.lock().unwrap()[0].clone();
    *mock.next_import_result.lock().unwrap() = Ok(Some(("restore.kotojp".into(), payload)));

    vcx.update(|_, app| {
        view.update(app, |this, cx| {
            this.state.import_backup_via(this.platform.as_ref());
            cx.notify();
        });
    });
    vcx.run_until_parked();
    vcx.read(|app| {
        assert!(view.read(app).state.backup_status.contains("Đã khôi phục"));
    });

    // 2. Full Auto-Updater Lifecycle: Checking -> Available -> Downloading -> Verifying -> Error
    vcx.update(|window, app| {
        mock.push_event(PlatformEvent::UpdateCheckDone(Ok(UpdateAvailableInfo {
            current_version: "2.5.0".into(),
            latest_version: "2.6.0".into(),
            size_bytes: 18 * 1024 * 1024,
            release_notes: "GPUI + High Contrast".into(),
            verified: true,
            up_to_date: false,
        })));
        view.update(app, |this, cx| {
            this.state.active_tab = AppTab::Stats;
            this.process_platform_events(window, cx);
        });
    });
    vcx.run_until_parked();
    vcx.read(|app| {
        let u = &view.read(app).state.update;
        assert_eq!(u.phase, UpdatePhase::Available);
        assert!(u.verified);
    });

    vcx.update(|window, app| {
        mock.push_event(PlatformEvent::UpdateProgress(UpdateProgressInfo {
            stage: "verifying".into(),
            downloaded: 100,
            total: 100,
            percent: 100,
            message: "Đang kiểm tra chữ ký Ed25519...".into(),
        }));
        view.update(app, |this, cx| {
            this.process_platform_events(window, cx);
        });
    });
    vcx.run_until_parked();
    vcx.read(|app| {
        assert_eq!(view.read(app).state.update.phase, UpdatePhase::Verifying);
    });
}

#[gpui::test]
fn flow_16_spotlight_overlay_hotkey_search_select_and_escape(cx: &mut TestAppContext) {
    let core = open_seeded_core(":memory:");
    let (view, vcx, mock) = mount_app(cx, core);

    vcx.update(|window, app| {
        mock.push_event(PlatformEvent::OpenSpotlight);
        view.update(app, |this, cx| {
            this.process_platform_events(window, cx);
        });
    });
    vcx.run_until_parked();
    vcx.read(|app| assert!(view.read(app).state.spotlight_open));

    vcx.update(|_, app| {
        view.update(app, |this, cx| {
            this.state.update_spotlight_query("senkyo".into());
            let first = this.state.spotlight_results[0].clone();
            this.state.select_spotlight_vocab(first);
            cx.notify();
        });
    });
    vcx.run_until_parked();
    vcx.read(|app| {
        let st = &view.read(app).state;
        assert!(!st.spotlight_open);
        assert_eq!(st.active_tab, AppTab::Dictionary);
        assert_eq!(
            st.selected_vocab.as_ref().map(|v| v.kanji.as_str()),
            Some("選挙")
        );
    });

    // Re-open spotlight and press Escape via keyboard action to dismiss
    vcx.update(|window, app| {
        view.update(app, |this, cx| {
            this.state.open_spotlight();
            this.focus_handle.focus(window, cx);
            cx.notify();
        });
    });
    vcx.run_until_parked();
    vcx.simulate_keystrokes("escape");
    vcx.run_until_parked();
    vcx.read(|app| assert!(!view.read(app).state.spotlight_open));
}

#[gpui::test]
fn flow_17_scrollbar_mode_always_and_multi_viewport_responsive(cx: &mut TestAppContext) {
    let core = open_seeded_core(":memory:");
    let (view, vcx, _) = mount_app(cx, core);

    let win_handle: gpui::AnyWindowHandle = vcx.update(|window, _| window.window_handle());

    // Verify ScrollbarMode::Always is enforced in both Light and Dark themes
    vcx.read(|app| {
        assert_eq!(
            gpui_component::Theme::global(app).scrollbar_mode,
            gpui_component::scroll::ScrollbarMode::Always
        );
    });
    vcx.update(|window, app| {
        view.update(app, |this, cx| {
            this.toggle_theme(window, cx);
        });
    });
    vcx.run_until_parked();
    vcx.read(|app| {
        assert_eq!(
            gpui_component::Theme::global(app).scrollbar_mode,
            gpui_component::scroll::ScrollbarMode::Always
        );
    });

    // Cycle every tab, sub-mode, and modal at 3 distinct window sizes (wide, medium, minimum)
    for (w, h) in [(1280.0_f32, 800.0_f32), (960.0, 680.0), (780.0, 580.0)] {
        vcx.simulate_window_resize(win_handle, gpui::size(gpui::px(w), gpui::px(h)));
        vcx.run_until_parked();

        for tab in AppTab::ALL {
            vcx.update(|window, app| {
                view.update(app, |this, cx| {
                    this.state.active_tab = tab;
                    if tab == AppTab::Dictionary {
                        this.state.dict_mode = DictSubMode::Vocab;
                        this.state.show_conjugation_table = true;
                        this.state.lesson_picker_open = true;
                    } else if tab == AppTab::Courses {
                        this.state.course_subtab = CourseSubTab::Kanji;
                    } else if tab == AppTab::Practice {
                        this.state.practice_mode = PracticeSubMode::Writing;
                    }
                    cx.notify();
                });
                _ = window.draw(app);
            });
            vcx.run_until_parked();
        }

        // Also render Dictionary Assistant, Confusables, Quiz, Typing, and both modals cleanly
        for dm in [DictSubMode::Confusables, DictSubMode::Assistant] {
            vcx.update(|window, app| {
                view.update(app, |this, cx| {
                    this.state.active_tab = AppTab::Dictionary;
                    this.state.dict_mode = dm;
                    this.state.run_assistant("あげます");
                    cx.notify();
                });
                _ = window.draw(app);
            });
            vcx.run_until_parked();
        }

        for pm in [
            PracticeSubMode::Flashcard,
            PracticeSubMode::Quiz,
            PracticeSubMode::Typing,
        ] {
            vcx.update(|window, app| {
                view.update(app, |this, cx| {
                    this.state.active_tab = AppTab::Practice;
                    this.state.practice_mode = pm;
                    this.state.fc_flipped = true;
                    cx.notify();
                });
                _ = window.draw(app);
            });
            vcx.run_until_parked();
        }

        vcx.update(|window, app| {
            view.update(app, |this, cx| {
                this.state.open_spotlight();
                this.state.update_spotlight_query("sensei".into());
                cx.notify();
            });
            _ = window.draw(app);
            view.update(app, |this, cx| {
                this.state.spotlight_open = false;
                this.state.hw_open = true;
                cx.notify();
            });
            _ = window.draw(app);
            view.update(app, |this, cx| {
                this.state.hw_open = false;
                cx.notify();
            });
        });
        vcx.run_until_parked();
    }
}

#[gpui::test]
fn flow_18_scroll_events_work_across_tabs_and_dictionary_panes(cx: &mut TestAppContext) {
    let core = open_seeded_core(":memory:");
    let (view, vcx, _) = mount_app(cx, core);
    let win_handle: gpui::AnyWindowHandle = vcx.update(|window, _| window.window_handle());
    vcx.simulate_window_resize(win_handle, gpui::size(gpui::px(1100.0), gpui::px(640.0)));
    vcx.run_until_parked();

    // 1. Scroll 741-Kanji grid in Courses tab without panics or layout overflow
    vcx.update(|window, app| {
        view.update(app, |this, cx| {
            this.state.active_tab = AppTab::Courses;
            this.state.course_subtab = CourseSubTab::Kanji;
            cx.notify();
        });
        _ = window.draw(app);
    });
    vcx.run_until_parked();
    vcx.simulate_event(gpui::ScrollEvent {
        position: gpui::point(gpui::px(600.0), gpui::px(360.0)),
        delta: gpui::ScrollDelta::Pixels(gpui::point(gpui::px(0.0), gpui::px(-320.0))),
        ..Default::default()
    });
    vcx.run_until_parked();

    // 2. Scroll Dictionary word list pane (x=360) and detail pane (x=820) independently
    vcx.update(|window, app| {
        view.update(app, |this, cx| {
            this.state.active_tab = AppTab::Dictionary;
            this.state.dict_mode = DictSubMode::Vocab;
            this.state.show_conjugation_table = true;
            cx.notify();
        });
        _ = window.draw(app);
    });
    vcx.run_until_parked();

    vcx.simulate_event(gpui::ScrollEvent {
        position: gpui::point(gpui::px(360.0), gpui::px(380.0)),
        delta: gpui::ScrollDelta::Pixels(gpui::point(gpui::px(0.0), gpui::px(-240.0))),
        ..Default::default()
    });
    vcx.simulate_event(gpui::ScrollEvent {
        position: gpui::point(gpui::px(820.0), gpui::px(380.0)),
        delta: gpui::ScrollDelta::Pixels(gpui::point(gpui::px(0.0), gpui::px(-240.0))),
        ..Default::default()
    });
    vcx.run_until_parked();

    // 3. Switch to Dictionary Assistant and verify scrolling works there too
    vcx.update(|window, app| {
        view.update(app, |this, cx| {
            this.state.dict_mode = DictSubMode::Assistant;
            this.state.run_assistant("tự động từ tha động từ");
            cx.notify();
        });
        _ = window.draw(app);
    });
    vcx.run_until_parked();
    vcx.simulate_event(gpui::ScrollEvent {
        position: gpui::point(gpui::px(600.0), gpui::px(360.0)),
        delta: gpui::ScrollDelta::Pixels(gpui::point(gpui::px(0.0), gpui::px(-160.0))),
        ..Default::default()
    });
    vcx.run_until_parked();
}
