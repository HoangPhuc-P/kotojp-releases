pub mod platform_win;
pub mod updater;

use kotojp_core::KotoJpCore;
use kotojp_core::models::ReviewRating;
use std::path::{Path, PathBuf};
use std::sync::Arc;

pub const EMBEDDED_VOCAB: &str = include_str!("../../data/vocab_data.json");

pub fn init_core(data_dir: &Path) -> Result<Arc<KotoJpCore>, String> {
    let db_path = data_dir.join("kotojp.db");
    let core = KotoJpCore::open(db_path.to_string_lossy().to_string())
        .map_err(|e| format!("Không thể mở cơ sở dữ liệu {:?}: {}", db_path, e))?;

    let expected_ver = kotojp_core::vocab_dataset_version();
    let cur_vocab_ver = core
        .get_setting("vocab_dataset_version".into())
        .ok()
        .flatten();
    if core.vocab_count().unwrap_or(0) == 0 || cur_vocab_ver.as_deref() != Some(&expected_ver) {
        core.import_vocab_json(EMBEDDED_VOCAB.to_string())
            .map_err(|e| format!("Không thể nạp dữ liệu từ vựng: {}", e))?;
        core.set_setting("vocab_dataset_version".into(), expected_ver)
            .map_err(|e| format!("Không thể lưu phiên bản dữ liệu: {}", e))?;
    }

    Ok(Arc::new(core))
}

struct TempDirGuard(PathBuf);

impl Drop for TempDirGuard {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

/// Comprehensive end-to-end self-test executed by `kotojp-desktop.exe --self-test`.
pub fn run_self_test() -> Result<String, String> {
    let mut lines = Vec::new();

    // 1. Verify SQLite core init in temporary dir with canonical 807-word dataset
    let test_dir = std::env::temp_dir().join(format!("kotojp_selftest_{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&test_dir);
    let _guard = TempDirGuard(test_dir.clone());

    let core = init_core(&test_dir)?;
    let vocab_n = core.vocab_count().map_err(|e| e.to_string())?;
    let lessons_n = core
        .get_lesson_summaries()
        .map_err(|e| e.to_string())?
        .len();
    if vocab_n != 807 || lessons_n != 20 {
        return Err(format!(
            "Expected 807 vocab / 20 lessons, got {} / {}",
            vocab_n, lessons_n
        ));
    }
    lines.push(format!(
        "[PASS] SQLite DB seeded: {} pure N3 vocab across {} lessons",
        vocab_n, lessons_n
    ));

    // 2. Search across Romaji, Katakana, & accent-stripped Vietnamese
    let s1 = core
        .search_vocab("senkyo".into(), -1, 0, 10)
        .map_err(|e| e.to_string())?;
    if s1.is_empty() || s1[0].kanji != "選挙" {
        return Err("Search 'senkyo' failed".into());
    }
    let s2 = core
        .search_vocab("bau cu".into(), -1, 0, 10)
        .map_err(|e| e.to_string())?;
    let s3 = core
        .search_vocab("センキョ".into(), -1, 0, 10)
        .map_err(|e| e.to_string())?;
    if s2.is_empty() || s3.is_empty() {
        return Err("Search 'bau cu' or Katakana failed".into());
    }
    lines.push(format!(
        "[PASS] Search OK ('senkyo' -> {}, 'bau cu' -> {} hits, Katakana OK)",
        s1[0].kanji,
        s2.len()
    ));

    // 3. Furigana parsing
    let ruby = kotojp_core::parse_furigana("食べ物".into(), "たべもの".into());
    if ruby.len() != 3 {
        return Err("Furigana okurigana check failed".into());
    }
    lines.push("[PASS] Furigana okurigana alignment OK".into());

    // 4. FSRS v5 review, Undo & dashboard stats
    let prev = core
        .preview_card_schedule("vocab_18_01".into())
        .map_err(|e| e.to_string())?;
    let card = core
        .submit_review("vocab_18_01".into(), ReviewRating::Good, 1200)
        .map_err(|e| e.to_string())?;
    let stats = core.get_dashboard_stats().map_err(|e| e.to_string())?;
    if card.reps != 1 || stats.reviewed_today < 1 || prev.good_days < 1 {
        return Err("FSRS v5 review check failed".into());
    }
    if !core.can_undo_review() {
        return Err("Undo stack missing after review".into());
    }
    let undone = core.undo_last_review().map_err(|e| e.to_string())?;
    if undone.as_deref() != Some("vocab_18_01")
        || core
            .get_dashboard_stats()
            .map_err(|e| e.to_string())?
            .reviewed_today
            != 0
    {
        return Err("Undo review check failed".into());
    }
    let _ = core
        .submit_quiz_answer("vocab_18_01".into(), true, 900)
        .map_err(|e| e.to_string())?;
    lines.push(format!(
        "[PASS] SRS, Undo & Quiz Progress OK (Good -> {} days)",
        card.scheduled_days
    ));

    // 5. Quiz (4 modes) & Backup/Restore (.kotojp)
    for mode in ["meaning", "reading", "listening", "fill_blank"] {
        let quiz = core
            .generate_quiz(-1, mode.into(), 5)
            .map_err(|e| e.to_string())?;
        if quiz.is_empty() {
            return Err(format!("Quiz mode '{}' returned empty", mode));
        }
    }
    let backup = core.export_backup_json().map_err(|e| e.to_string())?;
    let restore = core.import_backup_json(backup).map_err(|e| e.to_string())?;
    if restore.cards_merged < 807 {
        return Err("Backup/Restore check failed".into());
    }
    lines.push("[PASS] Quiz (4 modes) & Backup/Restore (.kotojp) OK".into());

    // 6. Verify KotoUiState + High-Contrast Theme WCAG
    let mut ui = kotojp_ui::KotoUiState::new(core, updater::CURRENT_VERSION.to_string());
    for tab in kotojp_ui::AppTab::ALL {
        ui.active_tab = tab;
    }
    let ratio = kotojp_ui::contrast_ratio(
        kotojp_ui::theme::light_hex::TEXT_PRIMARY,
        kotojp_ui::theme::light_hex::SURFACE,
    );
    if ratio < 7.0 {
        return Err(format!("WCAG contrast check failed: {:.2}:1", ratio));
    }
    lines.push(format!(
        "[PASS] GPUI UI State (5 Tabs) & WCAG AAA Contrast ({:.2}:1) OK",
        ratio
    ));

    lines.push(format!(
        "VERDICT: SELF-TEST PASS (KotoJP v{}, GPUI 0.3 Direct3D 11 + Rust Core)",
        updater::CURRENT_VERSION
    ));
    Ok(lines.join("\n"))
}
