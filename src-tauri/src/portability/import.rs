//! 导入：replace 暂存待重启；merge 当场合并偏好与白名单设置。

use std::fs::File;
use std::io::Read;
use std::path::{Path, PathBuf};

use rusqlite::Connection;
use serde::Deserialize;
use zip::ZipArchive;

use super::manifest::{
    PortabilityManifest, SECRET_SETTING_KEYS, SETTINGS_ALLOWLIST, DB_SCHEMA_MIN,
    PORTABILITY_VERSION,
};
use super::PENDING_DIR;
use crate::memory::db;
use crate::memory::MemoryStore;

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum PortabilityImportMode {
    Replace,
    Merge,
}

#[derive(Debug, serde::Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PortabilityImportResult {
    pub mode: String,
    pub needs_restart: bool,
    pub message: String,
}

#[derive(Debug, serde::Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PortabilityPendingStatus {
    pub pending: bool,
}

#[tauri::command]
pub fn portability_pending_status(
    app: tauri::AppHandle,
) -> Result<PortabilityPendingStatus, String> {
    use tauri::Manager;
    let data_dir = app
        .path()
        .app_data_dir()
        .map_err(|e| format!("portability_no_data_dir:{e}"))?;
    Ok(PortabilityPendingStatus {
        pending: data_dir.join(PENDING_DIR).join("manifest.json").is_file(),
    })
}

#[tauri::command]
pub async fn portability_import(
    app: tauri::AppHandle,
    store: tauri::State<'_, MemoryStore>,
    mode: PortabilityImportMode,
) -> Result<PortabilityImportResult, String> {
    use tauri::Manager;
    let data_dir = app
        .path()
        .app_data_dir()
        .map_err(|e| format!("portability_no_data_dir:{e}"))?;
    let picked = rfd::AsyncFileDialog::new()
        .add_filter("Bonsai portable", &["zip"])
        .pick_file()
        .await
        .ok_or_else(|| "portability_import_canceled".to_string())?;
    let zip_path = picked.path().to_path_buf();

    let extract_dir = data_dir.join("portable_import_extract");
    let _ = std::fs::remove_dir_all(&extract_dir);
    std::fs::create_dir_all(&extract_dir).map_err(|e| e.to_string())?;
    unzip_to(&zip_path, &extract_dir)?;
    let manifest = read_and_validate_manifest(&extract_dir)?;
    scan_text_for_secrets(&extract_dir)?;

    match mode {
        PortabilityImportMode::Replace => {
            let pending = data_dir.join(PENDING_DIR);
            let _ = std::fs::remove_dir_all(&pending);
            if std::fs::rename(&extract_dir, &pending).is_err() {
                // rename 跨盘失败时回落 copy
                copy_dir(&extract_dir, &pending)?;
                let _ = std::fs::remove_dir_all(&extract_dir);
            }
            Ok(PortabilityImportResult {
                mode: "replace".into(),
                needs_restart: true,
                message: "已暂存导入包。请完全退出应用后重新打开以完成替换。".into(),
            })
        }
        PortabilityImportMode::Merge => {
            let out = merge_into_live(store.inner(), &extract_dir, &manifest);
            let _ = std::fs::remove_dir_all(&extract_dir);
            out?;
            Ok(PortabilityImportResult {
                mode: "merge".into(),
                needs_restart: false,
                message: "已合并偏好与白名单设置（不含对话原文）。".into(),
            })
        }
    }
}

/// 启动早期、打开 MemoryStore **之前**调用。
pub fn apply_pending_import_if_any(data_dir: &Path) -> Result<bool, String> {
    let pending = data_dir.join(PENDING_DIR);
    if !pending.join("manifest.json").is_file() {
        return Ok(false);
    }
    let _manifest = read_and_validate_manifest(&pending)?;
    let staged_db = pending.join("data.sqlite");
    if !staged_db.is_file() {
        let _ = std::fs::remove_dir_all(&pending);
        return Err("portability_missing_db".into());
    }
    let live = data_dir.join("bonsai.sqlite3");
    if live.is_file() {
        let bak = data_dir.join(format!(
            "bonsai.sqlite3.pre-import-{}.bak",
            chrono::Local::now().format("%Y%m%d-%H%M%S")
        ));
        std::fs::copy(&live, &bak).map_err(|e| format!("portability_backup:{e}"))?;
    }
    std::fs::copy(&staged_db, &live).map_err(|e| format!("portability_replace_db:{e}"))?;
    let name = pending.join("persona_name.txt");
    if name.is_file() {
        std::fs::copy(&name, data_dir.join("persona_name.txt")).map_err(|e| e.to_string())?;
    }
    let perc = pending.join("perception.json");
    if perc.is_file() {
        std::fs::copy(&perc, data_dir.join("perception.json")).map_err(|e| e.to_string())?;
    }
    // settings_export 在 merge 路径用；replace 时 DB 已含脱敏 settings。
    let _ = std::fs::remove_dir_all(&pending);
    Ok(true)
}

fn unzip_to(zip_path: &Path, dest: &Path) -> Result<(), String> {
    let file = File::open(zip_path).map_err(|e| format!("portability_bad_zip:{e}"))?;
    let mut archive = ZipArchive::new(file).map_err(|e| format!("portability_bad_zip:{e}"))?;
    for i in 0..archive.len() {
        let mut file = archive
            .by_index(i)
            .map_err(|e| format!("portability_bad_zip:{e}"))?;
        let name = file
            .enclosed_name()
            .ok_or("portability_bad_zip")?
            .to_owned();
        // 只允许顶层文件，禁止路径穿越。
        if name.components().count() != 1 {
            return Err("portability_bad_zip".into());
        }
        let out = dest.join(&name);
        let mut outfile = File::create(&out).map_err(|e| e.to_string())?;
        std::io::copy(&mut file, &mut outfile).map_err(|e| e.to_string())?;
    }
    Ok(())
}

fn read_and_validate_manifest(dir: &Path) -> Result<PortabilityManifest, String> {
    let raw = std::fs::read_to_string(dir.join("manifest.json"))
        .map_err(|_| "portability_missing_manifest".to_string())?;
    let m: PortabilityManifest =
        serde_json::from_str(&raw).map_err(|_| "portability_missing_manifest".to_string())?;
    if m.portability_version != PORTABILITY_VERSION {
        return Err(format!(
            "portability_schema_mismatch:pack:{}:need:{}",
            m.portability_version, PORTABILITY_VERSION
        ));
    }
    let max = m.db_schema_max.max(crate::memory::db::SCHEMA_VERSION);
    let min = m.db_schema_min.max(DB_SCHEMA_MIN);
    if m.db_schema < min || m.db_schema > max {
        return Err(format!(
            "portability_schema_mismatch:{}:{}-{}",
            m.db_schema, min, max
        ));
    }
    Ok(m)
}

fn scan_text_for_secrets(dir: &Path) -> Result<(), String> {
    for entry in std::fs::read_dir(dir).map_err(|e| e.to_string())? {
        let path = entry.map_err(|e| e.to_string())?.path();
        if path.extension().and_then(|e| e.to_str()) == Some("sqlite") {
            continue;
        }
        if !path.is_file() {
            continue;
        }
        let mut buf = String::new();
        File::open(&path)
            .and_then(|mut f| f.read_to_string(&mut buf))
            .map_err(|e| e.to_string())?;
        if buf.contains("llm_cloud_entries") || looks_like_api_key(&buf) {
            return Err("portability_secret_leak".into());
        }
    }
    Ok(())
}

fn looks_like_api_key(s: &str) -> bool {
    s.contains("\"apiKey\"") || s.contains("\"api_key\"") || s.contains("sk-")
}

fn merge_into_live(
    store: &MemoryStore,
    extract: &Path,
    _manifest: &PortabilityManifest,
) -> Result<(), String> {
    let settings_path = extract.join("settings_export.json");
    let prefs_db = extract.join("data.sqlite");
    store
        .with_write(|conn| {
            if settings_path.is_file() {
                let raw = std::fs::read_to_string(&settings_path)
                    .map_err(|e| rusqlite::Error::ToSqlConversionFailure(Box::new(e)))?;
                let map: serde_json::Map<String, serde_json::Value> = serde_json::from_str(&raw)
                    .map_err(|e| rusqlite::Error::ToSqlConversionFailure(Box::new(e)))?;
                for (k, v) in map {
                    if !SETTINGS_ALLOWLIST.contains(&k.as_str()) {
                        continue;
                    }
                    if SECRET_SETTING_KEYS.contains(&k.as_str()) {
                        continue;
                    }
                    if let Some(s) = v.as_str() {
                        db::set_setting(conn, &k, s)?;
                    }
                }
            }
            if prefs_db.is_file() {
                merge_preferences(conn, &prefs_db)?;
            }
            Ok(())
        })
        .map_err(|e| e.to_string())
}

fn merge_preferences(live: &Connection, foreign_path: &Path) -> rusqlite::Result<()> {
    live.execute(
        "ATTACH DATABASE ?1 AS portable",
        rusqlite::params![foreign_path.to_string_lossy().as_ref()],
    )?;
    // 仅插入尚不存在同 content 的偏好 / 边界；不覆盖。
    let _ = live.execute(
        "INSERT INTO preferences (ts, category, content, confidence)
         SELECT ts, category, content, confidence FROM portable.preferences p
         WHERE p.invalid_at IS NULL AND NOT EXISTS (
           SELECT 1 FROM preferences x WHERE x.content = p.content AND x.invalid_at IS NULL
         )",
        [],
    );
    let _ = live.execute(
        "INSERT INTO boundaries (ts, content, source_fact_id)
         SELECT ts, content, NULL FROM portable.boundaries b
         WHERE NOT EXISTS (
           SELECT 1 FROM boundaries x WHERE x.content = b.content
         )",
        [],
    );
    live.execute("DETACH DATABASE portable", [])?;
    Ok(())
}

fn copy_dir(src: &Path, dst: &Path) -> Result<(), String> {
    std::fs::create_dir_all(dst).map_err(|e| e.to_string())?;
    for entry in std::fs::read_dir(src).map_err(|e| e.to_string())? {
        let entry = entry.map_err(|e| e.to_string())?;
        let to = dst.join(entry.file_name());
        std::fs::copy(entry.path(), to).map_err(|e| e.to_string())?;
    }
    Ok(())
}
