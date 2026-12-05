//! mcp.json 导入 / 导出（plan-mcp-parity M1）：兼容 Cursor/Claude 形态，不取代 DB。

use std::collections::{HashMap, HashSet};

use rusqlite::Connection;
use serde_json::{json, Map, Value};

use crate::mcp_discover::{parse_config_text, DiscoveredView, McpImportReport};
use crate::mcp_admin::{insert_server, list_raw, row_signature};

use super::now_conn;
use super::servers::RawRow;

fn home_str() -> Result<String, String> {
    std::env::var("HOME").map_err(|_| "no_home".into())
}

fn looks_secret(key: &str) -> bool {
    let k = key.to_ascii_uppercase();
    k.contains("TOKEN")
        || k.contains("SECRET")
        || k.contains("PASSWORD")
        || k.contains("API_KEY")
        || k.contains("AUTHORIZATION")
        || k == "KEY"
}

fn mask_kv(pairs: &[(String, String)]) -> Map<String, Value> {
    let mut m = Map::new();
    for (k, v) in pairs {
        let val = if looks_secret(k) || v.contains('•') {
            "***".into()
        } else {
            v.clone()
        };
        m.insert(k.clone(), Value::String(val));
    }
    m
}

fn parse_kv_json(json: &str) -> Vec<(String, String)> {
    serde_json::from_str::<HashMap<String, String>>(json)
        .map(|m| m.into_iter().collect())
        .unwrap_or_default()
}

fn row_to_export_entry(row: &RawRow) -> Value {
    if row.transport == "http" {
        let mut obj = Map::new();
        if let Some(url) = &row.url {
            obj.insert("url".into(), Value::String(url.clone()));
        }
        let headers = parse_kv_json(&row.headers_json);
        if !headers.is_empty() {
            obj.insert("headers".into(), Value::Object(mask_kv(&headers)));
        }
        Value::Object(obj)
    } else {
        let mut obj = Map::new();
        obj.insert(
            "command".into(),
            Value::String(row.command.clone().unwrap_or_default()),
        );
        let args: Vec<String> = serde_json::from_str(&row.args_json).unwrap_or_default();
        if !args.is_empty() {
            obj.insert(
                "args".into(),
                Value::Array(args.into_iter().map(Value::String).collect()),
            );
        }
        let env = parse_kv_json(&row.env_json);
        if !env.is_empty() {
            obj.insert("env".into(), Value::Object(mask_kv(&env)));
        }
        Value::Object(obj)
    }
}

/// 导出本机 servers → Cursor 风格 JSON（密钥占位 `***`）。
pub fn export_mcp_json(conn: &Connection) -> Result<String, String> {
    let rows = list_raw(conn).map_err(|e| e.to_string())?;
    let mut servers = Map::new();
    for row in rows {
        let name = if row.name.trim().is_empty() {
            row.id.clone()
        } else {
            row.name.clone()
        };
        servers.insert(name, row_to_export_entry(&row));
    }
    let root = json!({ "mcpServers": servers });
    serde_json::to_string_pretty(&root).map_err(|e| e.to_string())
}

/// 预览粘贴/文件文本；密钥在 DiscoveredView 里已 mask。
pub fn preview_mcp_json(conn: &Connection, text: &str) -> Result<Vec<DiscoveredView>, String> {
    let home = home_str()?;
    let existing: HashSet<String> = list_raw(conn)
        .map_err(|e| e.to_string())?
        .iter()
        .map(row_signature)
        .collect();
    let found = parse_config_text(text, "paste", &home);
    Ok(crate::mcp_discover::dedup_views(found, &existing))
}

/// 从文本导入所选 signature；默认 disabled（RK-04）。
pub fn import_mcp_json(
    conn: &Connection,
    text: &str,
    signatures: &[String],
) -> Result<McpImportReport, String> {
    let home = home_str()?;
    let want: HashSet<&str> = signatures.iter().map(|s| s.as_str()).collect();
    let existing: HashSet<String> = list_raw(conn)
        .map_err(|e| e.to_string())?
        .iter()
        .map(row_signature)
        .collect();
    let mut inserted = 0usize;
    let mut skipped = 0usize;
    let mut reported = HashSet::new();
    for s in parse_config_text(text, "paste", &home) {
        let sig = s.signature();
        if !want.contains(sig.as_str()) || !reported.insert(sig.clone()) {
            continue;
        }
        if existing.contains(&sig) {
            skipped += 1;
            continue;
        }
        insert_server(
            conn,
            &s.name,
            &s.transport,
            s.command.as_deref(),
            &s.args,
            s.url.as_deref(),
            &s.headers,
            &s.env,
        )?;
        inserted += 1;
    }
    Ok(McpImportReport { inserted, skipped })
}

#[tauri::command]
pub fn mcp_config_export(
    store: tauri::State<'_, crate::memory::MemoryStore>,
) -> Result<String, String> {
    let conn = now_conn(&store)?;
    export_mcp_json(&conn)
}

#[tauri::command]
pub fn mcp_config_preview(
    store: tauri::State<'_, crate::memory::MemoryStore>,
    text: String,
) -> Result<Vec<DiscoveredView>, String> {
    let conn = now_conn(&store)?;
    preview_mcp_json(&conn, &text)
}

#[tauri::command]
pub fn mcp_config_import(
    store: tauri::State<'_, crate::memory::MemoryStore>,
    text: String,
    signatures: Vec<String>,
) -> Result<McpImportReport, String> {
    let conn = now_conn(&store)?;
    import_mcp_json(&conn, &text, &signatures)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::mcp_admin::tests::mem_conn;

    #[test]
    fn export_masks_secret_env() {
        let conn = mem_conn();
        insert_server(
            &conn,
            "demo",
            "stdio",
            Some("npx"),
            &["-y".into(), "x".into()],
            None,
            &[],
            &[("API_KEY".into(), "sekrit".into()), ("PATH".into(), "/bin".into())],
        )
        .unwrap();
        let json = export_mcp_json(&conn).unwrap();
        assert!(json.contains("demo"));
        assert!(json.contains("***"));
        assert!(!json.contains("sekrit"));
        assert!(json.contains("/bin"));
    }

    #[test]
    fn preview_and_import_paste() {
        let conn = mem_conn();
        let text = r#"{
          "mcpServers": {
            "time": { "command": "npx", "args": ["-y", "mcp-time"] }
          }
        }"#;
        let preview = preview_mcp_json(&conn, text).unwrap();
        assert_eq!(preview.len(), 1);
        assert!(!preview[0].imported);
        let sig = preview[0].signature.clone();
        let report = import_mcp_json(&conn, text, &[sig.clone()]).unwrap();
        assert_eq!(report.inserted, 1);
        let again = import_mcp_json(&conn, text, &[sig]).unwrap();
        assert_eq!(again.skipped, 1);
        let rows = list_raw(&conn).unwrap();
        assert_eq!(rows.len(), 1);
        assert!(!rows[0].enabled);
    }
}
