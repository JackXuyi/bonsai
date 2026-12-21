//! 导出脱敏 zip。

use std::fs::File;
use std::io::{Read, Write};
use std::path::{Path, PathBuf};

use chrono::Local;
use rusqlite::Connection;
use serde::Deserialize;
use zip::write::SimpleFileOptions;
use zip::ZipWriter;

use super::manifest::{
    ManifestIncludes, PortabilityManifest, DB_SCHEMA_MIN, PORTABILITY_VERSION,
    SECRET_SETTING_KEYS, SETTINGS_ALLOWLIST,
};
use crate::memory::db;
use crate::memory::MemoryStore;

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PortabilityExportOptions {
    #[serde(default)]
    pub relationship_scores: bool,
}

#[derive(Debug, serde::Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PortabilityExportResult {
    pub path: String,
    pub byte_size: u64,
    pub relationship_scores: bool,
}

#[tauri::command]
pub async fn portability_export(
    app: tauri::AppHandle,
    store: tauri::State<'_, MemoryStore>,
    options: PortabilityExportOptions,
) -> Result<PortabilityExportResult, String> {
    use tauri::Manager;
    let data_dir = app
        .path()
        .app_data_dir()
        .map_err(|e| format!("portability_no_data_dir:{e}"))?;
    let stamp = Local::now().format("%Y%m%d").to_string();
    let picked = rfd::AsyncFileDialog::new()
        .set_file_name(format!("bonsai-{stamp}.zip"))
        .add_filter("Bonsai portable", &["zip"])
        .save_file()
        .await
        .ok_or_else(|| "portability_export_canceled".to_string())?;
    let dest = picked.path().to_path_buf();

    let staging = data_dir.join(format!("portable_export_staging_{stamp}"));
    let _ = std::fs::remove_dir_all(&staging);
    std::fs::create_dir_all(&staging).map_err(|e| format!("portability_stage:{e}"))?;

    let result = (|| -> Result<PortabilityExportResult, String> {
        let staged_db = staging.join("data.sqlite");
        // 一致性快照：VACUUM INTO（无需 rusqlite `backup` feature）。
        store
            .inner()
            .with_write(|src| {
                src.execute(
                    "VACUUM INTO ?1",
                    rusqlite::params![staged_db.to_string_lossy().as_ref()],
                )?;
                Ok(())
            })
            .map_err(|e| e.to_string())?;
        sanitize_db(&staged_db, options.relationship_scores)?;

        let settings_json = export_settings_json(&staged_db)?;
        std::fs::write(staging.join("settings_export.json"), settings_json)
            .map_err(|e| e.to_string())?;

        let mut includes = ManifestIncludes {
            relationship_scores: options.relationship_scores,
            persona_name: false,
            perception: false,
        };
        includes.persona_name = stage_persona_name(&data_dir, &staging)?;
        let perc_src = data_dir.join("perception.json");
        if perc_src.is_file() {
            std::fs::copy(&perc_src, staging.join("perception.json")).map_err(|e| e.to_string())?;
            includes.perception = true;
        }

        let schema = user_version(&staged_db)?;
        let manifest = PortabilityManifest {
            portability_version: PORTABILITY_VERSION,
            db_schema: schema,
            db_schema_min: DB_SCHEMA_MIN,
            db_schema_max: crate::memory::db::SCHEMA_VERSION,
            exported_at: Local::now().to_rfc3339(),
            includes,
            secrets_policy: "none".into(),
        };
        std::fs::write(
            staging.join("manifest.json"),
            serde_json::to_string_pretty(&manifest).map_err(|e| e.to_string())?,
        )
        .map_err(|e| e.to_string())?;

        scan_staging_for_secrets(&staging)?;
        write_zip(&staging, &dest)?;
        let meta = std::fs::metadata(&dest).map_err(|e| e.to_string())?;
        Ok(PortabilityExportResult {
            path: dest.display().to_string(),
            byte_size: meta.len(),
            relationship_scores: options.relationship_scores,
        })
    })();

    let _ = std::fs::remove_dir_all(&staging);
    result
}

/// 称呼覆盖文件可选：未改过默认名时仍把当前有效名写入包，换机后 K2/K3 能对上。
pub(crate) fn stage_persona_name(data_dir: &Path, staging: &Path) -> Result<bool, String> {
    let dest = staging.join("persona_name.txt");
    let src = data_dir.join("persona_name.txt");
    if src.is_file() {
        std::fs::copy(&src, &dest).map_err(|e| e.to_string())?;
        return Ok(true);
    }
    let name = crate::persona::load_runtime(data_dir).name;
    if name.trim().is_empty() {
        return Ok(false);
    }
    std::fs::write(&dest, name).map_err(|e| e.to_string())?;
    Ok(true)
}

fn user_version(path: &Path) -> Result<i64, String> {
    let conn = Connection::open(path).map_err(|e| e.to_string())?;
    conn.query_row("PRAGMA user_version", [], |r| r.get(0))
        .map_err(|e| e.to_string())
}

fn sanitize_db(path: &Path, keep_relationship_scores: bool) -> Result<(), String> {
    let conn = Connection::open(path).map_err(|e| e.to_string())?;
    for key in SECRET_SETTING_KEYS {
        conn.execute("DELETE FROM settings WHERE key = ?1", rusqlite::params![key])
            .map_err(|e| e.to_string())?;
    }
    // MCP 密钥字段清空（若表存在）。
    let _ = conn.execute(
        "UPDATE mcp_servers SET headers_json = '{}', env_json = '{}'",
        [],
    );
    if !keep_relationship_scores {
        let _ = conn.execute("DELETE FROM relationship_progress", []);
    }
    Ok(())
}

fn export_settings_json(db_path: &Path) -> Result<String, String> {
    let conn = Connection::open(db_path).map_err(|e| e.to_string())?;
    let mut map = serde_json::Map::new();
    for key in SETTINGS_ALLOWLIST {
        if let Ok(Some(v)) = db::get_setting(&conn, key) {
            map.insert((*key).to_string(), serde_json::Value::String(v));
        }
    }
    serde_json::to_string_pretty(&serde_json::Value::Object(map)).map_err(|e| e.to_string())
}

fn scan_staging_for_secrets(dir: &Path) -> Result<(), String> {
    for entry in std::fs::read_dir(dir).map_err(|e| e.to_string())? {
        let entry = entry.map_err(|e| e.to_string())?;
        let path = entry.path();
        if path.extension().and_then(|e| e.to_str()) == Some("sqlite") {
            continue; // binary; already sanitized via SQL
        }
        if path.is_file() {
            let mut buf = String::new();
            File::open(&path)
                .and_then(|mut f| f.read_to_string(&mut buf))
                .map_err(|e| e.to_string())?;
            if buf.contains("llm_cloud_entries")
                || buf.contains("\"api_key\"")
                || buf.contains("sk-")
            {
                return Err("portability_secret_leak".into());
            }
        }
    }
    Ok(())
}

fn write_zip(staging: &Path, dest: &PathBuf) -> Result<(), String> {
    let file = File::create(dest).map_err(|e| e.to_string())?;
    let mut zip = ZipWriter::new(file);
    let opts = SimpleFileOptions::default().compression_method(zip::CompressionMethod::Deflated);
    for entry in std::fs::read_dir(staging).map_err(|e| e.to_string())? {
        let entry = entry.map_err(|e| e.to_string())?;
        let path = entry.path();
        if !path.is_file() {
            continue;
        }
        let name = path
            .file_name()
            .and_then(|n| n.to_str())
            .ok_or("portability_bad_name")?;
        zip.start_file(name, opts).map_err(|e| e.to_string())?;
        let mut f = File::open(&path).map_err(|e| e.to_string())?;
        let mut buf = Vec::new();
        f.read_to_end(&mut buf).map_err(|e| e.to_string())?;
        zip.write_all(&buf).map_err(|e| e.to_string())?;
    }
    zip.finish().map_err(|e| e.to_string())?;
    Ok(())
}
