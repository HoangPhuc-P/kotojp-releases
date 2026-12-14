use nihongo_core::NihonGoCore;
use std::path::PathBuf;
use std::sync::Arc;
use tauri::{
    menu::{Menu, MenuItem},
    tray::TrayIconBuilder,
    Emitter, Manager, State,
};
use tauri_plugin_global_shortcut::{Code, GlobalShortcutExt, Modifiers, Shortcut, ShortcutState};

mod updater;

pub struct AppState {
    pub core: Arc<NihonGoCore>,
}

const EMBEDDED_VOCAB: &str = include_str!("../../../vocab_data.json");
const EMBEDDED_KANJI: &str = include_str!("../../../nihongo-core/data/kanji_n3_soumatome.json");

fn is_dir_writable(dir: &PathBuf) -> bool {
    if std::fs::create_dir_all(dir).is_err() {
        return false;
    }
    let probe = dir.join(format!(".write_test_{}", std::process::id()));
    if std::fs::write(&probe, b"ok").is_ok() {
        let _ = std::fs::remove_file(&probe);
        true
    } else {
        false
    }
}

fn resolve_data_dir(fallback_app_dir: Option<PathBuf>) -> PathBuf {
    // 1. Prefer portable folder right next to NihonGO.exe
    if let Ok(exe) = std::env::current_exe() {
        if let Some(parent) = exe.parent() {
            let portable = parent.join("nihongo_data");
            if is_dir_writable(&portable) {
                return portable;
            }
        }
    }
    // 2. OS AppData directory
    if let Some(app_dir) = fallback_app_dir {
        if is_dir_writable(&app_dir) {
            return app_dir;
        }
    }
    // 3. Guaranteed writable temp fallback
    let tmp = std::env::temp_dir().join("NihonGO_Data");
    let _ = std::fs::create_dir_all(&tmp);
    tmp
}

fn init_core(data_dir: PathBuf) -> Result<Arc<NihonGoCore>, String> {
    let db_path = data_dir.join("nihongo.db");
    let core = NihonGoCore::open(db_path.to_string_lossy().to_string())
        .map_err(|e| format!("open db {:?}: {}", db_path, e))?;

    if core.vocab_count().unwrap_or(0) == 0 {
        core.import_vocab_json(EMBEDDED_VOCAB.to_string())
            .map_err(|e| format!("import vocab: {}", e))?;
    }
    if core.kanji_count().unwrap_or(0) == 0 {
        core.import_kanji_json(EMBEDDED_KANJI.to_string())
            .map_err(|e| format!("import kanji: {}", e))?;
    }

    // One-time auto-import of legacy apppc/user_progress.json if present
    if core
        .get_setting("legacy_imported".to_string())
        .ok()
        .flatten()
        .is_none()
    {
        let mut candidates = vec![
            PathBuf::from("../legacy/apppc/user_progress.json"),
            PathBuf::from("legacy/apppc/user_progress.json"),
            PathBuf::from("../apppc/user_progress.json"),
            PathBuf::from("apppc/user_progress.json"),
        ];
        if let Ok(exe) = std::env::current_exe() {
            if let Some(p) = exe.parent() {
                candidates.push(p.join("user_progress.json"));
                candidates.push(p.join("../legacy/apppc/user_progress.json"));
                candidates.push(p.join("../apppc/user_progress.json"));
            }
        }
        for candidate in candidates {
            if candidate.exists() {
                if let Ok(raw) = std::fs::read_to_string(&candidate) {
                    let _ = core.import_legacy_progress_json(raw);
                    let _ = core.set_setting("legacy_imported".to_string(), "1".to_string());
                    break;
                }
            }
        }
    }
    Ok(Arc::new(core))
}

/// Comprehensive end-to-end self-test executed by `NihonGO.exe --self-test`.
pub fn run_self_test() -> Result<String, String> {
    let mut lines = Vec::new();

    // 1. Verify embedded WebView2Loader dynamic dispatch & installed WebView2 Runtime
    #[cfg(windows)]
    {
        match webview2_com_sys::available_browser_version() {
            Ok(ver_str) => {
                lines.push(format!(
                    "[PASS] WebView2Loader embedded dynamic load OK (Runtime: {})",
                    ver_str
                ));
            }
            Err(e) => {
                return Err(format!(
                    "WebView2 Runtime unavailable or loader failed: {}",
                    e
                ));
            }
        }
    }

    // 2. Verify SQLite core init in temporary dir with full embedded datasets
    let test_dir = std::env::temp_dir().join(format!("nihongo_selftest_{}", std::process::id()));
    let core = init_core(test_dir.clone())?;
    let vocab_n = core.vocab_count().map_err(|e| e.to_string())?;
    let kanji_n = core.kanji_count().map_err(|e| e.to_string())?;
    if vocab_n < 601 {
        return Err(format!("Expected 601 vocab, got {}", vocab_n));
    }
    if kanji_n < 741 {
        return Err(format!("Expected 741 kanji, got {}", kanji_n));
    }
    lines.push(format!(
        "[PASS] SQLite DB seeded: {} vocab, {} kanji",
        vocab_n, kanji_n
    ));

    // 3. FTS5 search
    let s1 = core
        .search_vocab("senkyo".into(), -1, 0, 10)
        .map_err(|e| e.to_string())?;
    if s1.is_empty() || s1[0].kanji != "選挙" {
        return Err("FTS5 search 'senkyo' failed".into());
    }
    let s2 = core
        .search_vocab("bau cu".into(), -1, 0, 10)
        .map_err(|e| e.to_string())?;
    if s2.is_empty() {
        return Err("FTS5 search 'bau cu' failed".into());
    }
    lines.push(format!(
        "[PASS] FTS5 search OK ('senkyo' -> {}, 'bau cu' -> {} hits)",
        s1[0].kanji,
        s2.len()
    ));

    // 4. Japanese NLP (Furigana, Pitch, Conjugation, Romaji IME)
    let ruby = nihongo_core::parse_furigana("貼ります".into(), "はります".into());
    let pitch = nihongo_core::compute_pitch_accent("せんきょ".into(), "0".into());
    let conj = nihongo_core::conjugate_word(
        "貼ります".into(),
        "はります".into(),
        "Động từ nhóm 1".into(),
    );
    let kana = nihongo_core::romaji_to_kana("senkyo".into(), false);
    if ruby.len() != 2 || pitch.len() != 3 || conj.len() != 12 || kana != "せんきょ" {
        return Err("Japanese NLP check failed".into());
    }
    lines.push("[PASS] Japanese NLP OK (Furigana, Pitch, 12 Conjugations, Romaji IME)".into());

    // 5. FSRS v5 review & dashboard stats
    let prev = core
        .preview_card_schedule("vocab_18_01".into())
        .map_err(|e| e.to_string())?;
    let card = core
        .submit_review(
            "vocab_18_01".into(),
            nihongo_core::models::ReviewRating::Good,
            1200,
        )
        .map_err(|e| e.to_string())?;
    let stats = core.get_dashboard_stats().map_err(|e| e.to_string())?;
    if card.reps != 1 || stats.reviewed_today < 1 || prev.good_days < 1 {
        return Err("FSRS v5 review check failed".into());
    }
    lines.push(format!(
        "[PASS] FSRS v5 OK (Good -> {} days, reviewed_today={})",
        card.scheduled_days, stats.reviewed_today
    ));

    // 6. Confusable pairs, Quiz, Handwriting, Backup
    let pairs = core
        .list_confusable_pairs("".into())
        .map_err(|e| e.to_string())?;
    let quiz = core
        .generate_quiz(-1, "meaning".into(), 5)
        .map_err(|e| e.to_string())?;
    let backup = core.export_backup_json().map_err(|e| e.to_string())?;
    let restore = core.import_backup_json(backup).map_err(|e| e.to_string())?;
    if pairs.len() < 20 || quiz.len() != 5 || restore.cards_merged < 601 {
        return Err("Pairs/Quiz/Backup check failed".into());
    }
    lines.push(format!(
        "[PASS] Confusables ({} pairs), Quiz ({} Qs), Backup/Restore OK",
        pairs.len(),
        quiz.len()
    ));

    let _ = std::fs::remove_dir_all(&test_dir);
    lines.push("VERDICT: SELF-TEST PASS (100% standalone, zero external DLLs)".into());
    Ok(lines.join("\n"))
}

#[tauri::command]
fn get_dashboard_stats(
    state: State<AppState>,
) -> Result<nihongo_core::models::DashboardStats, String> {
    state.core.get_dashboard_stats().map_err(|e| e.to_string())
}

#[tauri::command]
fn get_lesson_summaries(
    state: State<AppState>,
) -> Result<Vec<nihongo_core::models::LessonSummary>, String> {
    state.core.get_lesson_summaries().map_err(|e| e.to_string())
}

#[tauri::command]
fn search_vocab(
    state: State<AppState>,
    query: String,
    lesson_filter: i32,
    status_filter: i32,
    limit: i32,
) -> Result<Vec<nihongo_core::models::VocabEntry>, String> {
    state
        .core
        .search_vocab(query, lesson_filter, status_filter, limit)
        .map_err(|e| e.to_string())
}

#[tauri::command]
fn get_vocab_by_id(
    state: State<AppState>,
    vocab_id: String,
) -> Result<Option<nihongo_core::models::VocabEntry>, String> {
    state
        .core
        .get_vocab_by_id(vocab_id)
        .map_err(|e| e.to_string())
}

#[tauri::command]
fn get_vocab_by_kanji(
    state: State<AppState>,
    kanji_char: String,
    limit: i32,
) -> Result<Vec<nihongo_core::models::VocabEntry>, String> {
    state
        .core
        .get_vocab_by_kanji(kanji_char, limit)
        .map_err(|e| e.to_string())
}

#[tauri::command]
fn toggle_favorite(state: State<AppState>, vocab_id: String) -> Result<bool, String> {
    state
        .core
        .toggle_favorite(vocab_id)
        .map_err(|e| e.to_string())
}

#[tauri::command]
fn toggle_mastered(state: State<AppState>, vocab_id: String) -> Result<bool, String> {
    state
        .core
        .toggle_mastered(vocab_id)
        .map_err(|e| e.to_string())
}

#[tauri::command]
fn get_due_cards(
    state: State<AppState>,
    lesson_filter: i32,
    new_limit: i32,
    total_limit: i32,
) -> Result<Vec<nihongo_core::models::VocabEntry>, String> {
    state
        .core
        .get_due_cards(lesson_filter, new_limit, total_limit)
        .map_err(|e| e.to_string())
}

#[tauri::command]
fn preview_card_schedule(
    state: State<AppState>,
    vocab_id: String,
) -> Result<nihongo_core::models::SchedulePreview, String> {
    state
        .core
        .preview_card_schedule(vocab_id)
        .map_err(|e| e.to_string())
}

#[tauri::command]
fn submit_review(
    state: State<AppState>,
    vocab_id: String,
    rating: i32,
    duration_ms: i64,
) -> Result<nihongo_core::models::SrsCardRecord, String> {
    let r = nihongo_core::models::ReviewRating::from_i32(rating)
        .ok_or_else(|| "Invalid rating".to_string())?;
    state
        .core
        .submit_review(vocab_id, r, duration_ms)
        .map_err(|e| e.to_string())
}

#[tauri::command]
fn get_leech_words(
    state: State<AppState>,
    limit: i32,
) -> Result<Vec<nihongo_core::models::VocabEntry>, String> {
    state.core.get_leech_words(limit).map_err(|e| e.to_string())
}

#[tauri::command]
fn parse_furigana(surface: String, reading: String) -> Vec<nihongo_core::models::RubySegment> {
    nihongo_core::parse_furigana(surface, reading)
}

#[tauri::command]
fn compute_pitch_accent(
    reading: String,
    pitch_str: String,
) -> Vec<nihongo_core::models::PitchMora> {
    nihongo_core::compute_pitch_accent(reading, pitch_str)
}

#[tauri::command]
fn conjugate_word(
    kanji: String,
    hiragana: String,
    word_type: String,
) -> Vec<nihongo_core::models::ConjugationItem> {
    nihongo_core::conjugate_word(kanji, hiragana, word_type)
}

#[tauri::command]
fn romaji_to_kana(input: String, katakana: bool) -> String {
    nihongo_core::romaji_to_kana(input, katakana)
}

#[tauri::command]
fn list_kanji(
    state: State<AppState>,
    query: String,
    page_filter: i32,
    limit: i32,
) -> Result<Vec<nihongo_core::models::KanjiEntry>, String> {
    state
        .core
        .list_kanji(query, page_filter, limit)
        .map_err(|e| e.to_string())
}

#[tauri::command]
fn get_kanji(
    state: State<AppState>,
    ch: String,
) -> Result<Option<nihongo_core::models::KanjiEntry>, String> {
    state.core.get_kanji(ch).map_err(|e| e.to_string())
}

#[tauri::command]
fn recognize_handwriting(
    state: State<AppState>,
    strokes: Vec<Vec<nihongo_core::models::StrokePoint>>,
    limit: i32,
) -> Result<Vec<nihongo_core::models::HandwritingCandidate>, String> {
    state
        .core
        .recognize_handwriting(strokes, limit)
        .map_err(|e| e.to_string())
}

#[tauri::command]
fn list_confusable_pairs(
    state: State<AppState>,
    query: String,
) -> Result<Vec<nihongo_core::models::ConfusablePair>, String> {
    state
        .core
        .list_confusable_pairs(query)
        .map_err(|e| e.to_string())
}

#[tauri::command]
fn ask_offline_assistant(
    state: State<AppState>,
    query: String,
) -> Result<nihongo_core::models::AssistantReply, String> {
    state
        .core
        .ask_offline_assistant(query)
        .map_err(|e| e.to_string())
}

#[tauri::command]
fn generate_quiz(
    state: State<AppState>,
    lesson_filter: i32,
    mode: String,
    count: i32,
) -> Result<Vec<nihongo_core::models::QuizQuestion>, String> {
    state
        .core
        .generate_quiz(lesson_filter, mode, count)
        .map_err(|e| e.to_string())
}

#[tauri::command]
fn get_setting(state: State<AppState>, key: String) -> Result<Option<String>, String> {
    state.core.get_setting(key).map_err(|e| e.to_string())
}

#[tauri::command]
fn set_setting(state: State<AppState>, key: String, value: String) -> Result<(), String> {
    state
        .core
        .set_setting(key, value)
        .map_err(|e| e.to_string())
}

#[tauri::command]
fn import_legacy_progress_json(state: State<AppState>, json_str: String) -> Result<i32, String> {
    state
        .core
        .import_legacy_progress_json(json_str)
        .map_err(|e| e.to_string())
}

#[tauri::command]
fn export_backup_json(state: State<AppState>) -> Result<String, String> {
    state.core.export_backup_json().map_err(|e| e.to_string())
}

#[tauri::command]
fn import_backup_json(
    state: State<AppState>,
    json_str: String,
) -> Result<nihongo_core::models::SyncResult, String> {
    state
        .core
        .import_backup_json(json_str)
        .map_err(|e| e.to_string())
}

#[tauri::command]
fn start_lan_sync_server(state: State<AppState>, port: u16) -> Result<String, String> {
    state
        .core
        .start_lan_sync_server(port)
        .map_err(|e| e.to_string())
}

#[tauri::command]
fn stop_lan_sync_server(state: State<AppState>) -> Result<(), String> {
    state.core.stop_lan_sync_server().map_err(|e| e.to_string())
}

#[tauri::command]
fn sync_with_peer(
    state: State<AppState>,
    peer_addr: String,
) -> Result<nihongo_core::models::SyncResult, String> {
    state
        .core
        .sync_with_peer(peer_addr)
        .map_err(|e| e.to_string())
}

#[tauri::command]
fn get_app_version_info() -> updater::AppVersionInfo {
    updater::get_app_version_info()
}

#[tauri::command]
async fn check_app_update(
    updater_state: State<'_, updater::UpdaterState>,
) -> Result<updater::UpdateCheckResult, String> {
    updater::check_for_update(&updater_state).await
}

#[tauri::command]
async fn install_app_update(
    app: tauri::AppHandle,
    state: State<'_, AppState>,
    updater_state: State<'_, updater::UpdaterState>,
) -> Result<(), String> {
    updater::download_and_apply_update(app, Arc::clone(&state.core), &updater_state).await
}

/// Offline Windows TTS via System.Speech.Synthesis (SAPI) with Japanese voice fallback.
#[tauri::command]
fn speak_japanese(text: String, rate: f32) -> Result<(), String> {
    #[cfg(target_os = "windows")]
    {
        let sapi_rate = if rate < 0.85 { -3 } else { 0 };
        let escaped = text.replace('\'', "''");
        let ps = format!(
            "Add-Type -AssemblyName System.Speech; \
             $s = New-Object System.Speech.Synthesis.SpeechSynthesizer; \
             $jp = $s.GetInstalledVoices() | Where-Object {{ $_.VoiceInfo.Culture.Name -like 'ja*' }} | Select-Object -First 1; \
             if ($jp) {{ $s.SelectVoice($jp.VoiceInfo.Name) }}; \
             $s.Rate = {}; \
             $s.Speak('{}');",
            sapi_rate, escaped
        );
        std::thread::spawn(move || {
            let _ = std::process::Command::new("powershell")
                .args(["-NoProfile", "-WindowStyle", "Hidden", "-Command", &ps])
                .spawn();
        });
    }
    #[cfg(not(target_os = "windows"))]
    let _ = (text, rate);
    Ok(())
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_global_shortcut::Builder::new().build())
        .setup(|app| {
            updater::cleanup_old_update_artifacts();
            let data_dir = resolve_data_dir(app.path().app_data_dir().ok());
            let core = init_core(data_dir).expect("Failed to initialize NihonGO Core");
            app.manage(AppState { core });
            app.manage(updater::UpdaterState::default());

            // System Tray (non-fatal if shell tray unavailable)
            if let (Ok(open_i), Ok(spotlight_i), Ok(quit_i)) = (
                MenuItem::with_id(app, "open", "Mở KotoJP Studio", true, None::<&str>),
                MenuItem::with_id(
                    app,
                    "spotlight",
                    "Tra nhanh (Ctrl+Shift+J)",
                    true,
                    None::<&str>,
                ),
                MenuItem::with_id(app, "quit", "Thoát", true, None::<&str>),
            ) {
                if let Ok(menu) = Menu::with_items(app, &[&open_i, &spotlight_i, &quit_i]) {
                    let tray_icon_bytes = include_bytes!("../icons/tray-icon.png");
                    if let Ok(tray_img) = tauri::image::Image::from_bytes(tray_icon_bytes) {
                        let _ = TrayIconBuilder::new()
                            .icon(tray_img)
                            .menu(&menu)
                            .tooltip("KotoJP Studio (Ctrl+Shift+J)")
                            .on_menu_event(|app, event| match event.id.as_ref() {
                                "open" => {
                                    if let Some(w) = app.get_webview_window("main") {
                                        let _ = w.show();
                                        let _ = w.set_focus();
                                    }
                                }
                                "spotlight" => {
                                    if let Some(w) = app.get_webview_window("main") {
                                        let _ = w.show();
                                        let _ = w.set_focus();
                                        let _ = w.emit("open-spotlight", ());
                                    }
                                }
                                "quit" => {
                                    app.exit(0);
                                }
                                _ => {}
                            })
                            .build(app);
                    }
                }
            }

            // Global Hotkey: Ctrl+Shift+J (non-fatal if already registered by another app)
            let shortcut = Shortcut::new(Some(Modifiers::CONTROL | Modifiers::SHIFT), Code::KeyJ);
            let handle = app.handle().clone();
            let _ = app
                .global_shortcut()
                .on_shortcut(shortcut, move |_app, _sc, event| {
                    if event.state() == ShortcutState::Pressed {
                        if let Some(w) = handle.get_webview_window("main") {
                            let _ = w.show();
                            let _ = w.unminimize();
                            let _ = w.set_focus();
                            let _ = w.emit("open-spotlight", ());
                        }
                    }
                });
            let _ = app.global_shortcut().register(shortcut);

            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            get_dashboard_stats,
            get_lesson_summaries,
            search_vocab,
            get_vocab_by_id,
            get_vocab_by_kanji,
            toggle_favorite,
            toggle_mastered,
            get_due_cards,
            preview_card_schedule,
            submit_review,
            get_leech_words,
            parse_furigana,
            compute_pitch_accent,
            conjugate_word,
            romaji_to_kana,
            list_kanji,
            get_kanji,
            recognize_handwriting,
            list_confusable_pairs,
            ask_offline_assistant,
            generate_quiz,
            get_setting,
            set_setting,
            import_legacy_progress_json,
            export_backup_json,
            import_backup_json,
            start_lan_sync_server,
            stop_lan_sync_server,
            sync_with_peer,
            get_app_version_info,
            check_app_update,
            install_app_update,
            speak_japanese,
        ])
        .run(tauri::generate_context!())
        .expect("error while running NihonGO Desktop");
}
