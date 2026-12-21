//! Tauri 命令：目录 / 搜索 / 安装。

use std::collections::HashMap;
use std::path::PathBuf;

use serde::Serialize;
use tauri::Manager;

use super::catalog::{load_catalog, CatalogSource};
use super::catalog_settings;
use super::install::{finish_install, prepare_install, InstallFields, InstallPrep, InstallResult};
use super::local::{merge_catalog, scan_local, LocalCapability, MergedItem};
use crate::mcp_admin::AgentState;

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct MarketCatalogView {
    pub catalog_items: Vec<MergedItem>,
    pub local_only: Vec<LocalCapability>,
    pub source: CatalogSource,
    pub fetched_at: Option<String>,
    pub refresh_error: Option<String>,
}

fn app_data_dir(app: &tauri::AppHandle) -> Result<PathBuf, String> {
    app.path().app_data_dir().map_err(|e| e.to_string())
}

#[tauri::command]
pub fn market_catalog(
    app: tauri::AppHandle,
    store: tauri::State<'_, crate::memory::MemoryStore>,
    agent: tauri::State<'_, AgentState>,
    force: Option<bool>,
) -> Result<MarketCatalogView, String> {
    let app_data = app_data_dir(&app)?;
    let (url, ttl) = {
        let conn = store.read_guard().map_err(|e| e.to_string())?;
        catalog_settings(&conn)
    };
    // 目录可能联网（最长 ~15s），扫描本机前必须放锁。
    let loaded = load_catalog(&app_data, force.unwrap_or(false), url.as_deref(), ttl);
    let conn = store.read_guard().map_err(|e| e.to_string())?;
    let (mcps, skills) = scan_local(&conn, &agent.skills_dir)?;
    let (catalog_items, local_only) = merge_catalog(&loaded.catalog, &mcps, &skills);
    Ok(MarketCatalogView {
        catalog_items,
        local_only,
        source: loaded.source,
        fetched_at: loaded.fetched_at,
        refresh_error: loaded.refresh_error,
    })
}

#[tauri::command]
pub fn market_search_cmd(
    app: tauri::AppHandle,
    store: tauri::State<'_, crate::memory::MemoryStore>,
    agent: tauri::State<'_, AgentState>,
    query: Option<String>,
    kind: Option<String>,
    scope: Option<String>,
) -> Result<MarketCatalogView, String> {
    let mut view = market_catalog(app, store, agent, Some(false))?;
    let q = query.unwrap_or_default().trim().to_lowercase();
    let kind = kind.unwrap_or_default();
    let scope = scope.unwrap_or_else(|| "all".into());

    if scope == "local" {
        view.catalog_items.clear();
    }
    if scope == "catalog" {
        view.local_only.clear();
    }
    if !kind.is_empty() && kind != "all" {
        view.catalog_items.retain(|i| i.item.kind == kind);
        view.local_only.retain(|i| i.kind == kind);
    }
    if !q.is_empty() {
        view.catalog_items.retain(|i| {
            i.item.name.to_lowercase().contains(&q)
                || i.item.summary.to_lowercase().contains(&q)
                || i.item.tags.iter().any(|t| t.to_lowercase().contains(&q))
                || i.item.id.to_lowercase().contains(&q)
        });
        view.local_only.retain(|i| {
            i.name.to_lowercase().contains(&q) || i.id.to_lowercase().contains(&q)
        });
    }
    Ok(view)
}

#[tauri::command]
pub fn market_install(
    app: tauri::AppHandle,
    store: tauri::State<'_, crate::memory::MemoryStore>,
    agent: tauri::State<'_, AgentState>,
    id: String,
    fields: Option<HashMap<String, String>>,
) -> Result<InstallResult, String> {
    let app_data = app_data_dir(&app)?;
    let (url, ttl) = {
        let conn = store.read_guard().map_err(|e| e.to_string())?;
        catalog_settings(&conn)
    };
    let loaded = load_catalog(&app_data, false, url.as_deref(), ttl);
    let item = super::install::find_item(&loaded.catalog.items, &id)?.clone();
    let fields: InstallFields = fields.unwrap_or_default();
    let prep = prepare_install(&agent.skills_dir, &item)?;
    match prep {
        InstallPrep::Skill { .. } => {
            // Skill 只落盘；用只读连接即可，真正写入在文件系统。
            let conn = store.read_guard().map_err(|e| e.to_string())?;
            finish_install(&conn, &agent.skills_dir, &item, &fields, prep)
        }
        InstallPrep::Mcp => {
            let conn = store.write_guard().map_err(|e| e.to_string())?;
            finish_install(&conn, &agent.skills_dir, &item, &fields, prep)
        }
    }
}

#[tauri::command]
pub fn market_installed(
    store: tauri::State<'_, crate::memory::MemoryStore>,
    agent: tauri::State<'_, AgentState>,
) -> Result<Vec<LocalCapability>, String> {
    let conn = store.read_guard().map_err(|e| e.to_string())?;
    let (mcps, skills) = scan_local(&conn, &agent.skills_dir)?;
    let mut out = Vec::new();
    for m in mcps {
        if let Some(mid) = m.market_id {
            out.push(LocalCapability {
                kind: "mcp".into(),
                id: mid,
                name: m.name,
                enabled: m.enabled,
                origin: super::local::LocalOrigin::Market,
                version: m.market_version,
                draft: false,
            });
        }
    }
    for s in skills {
        if let Some(mid) = s.market_id {
            out.push(LocalCapability {
                kind: "skill".into(),
                id: mid,
                name: s.name,
                enabled: s.enabled,
                origin: super::local::LocalOrigin::Market,
                version: s.market_version,
                draft: false,
            });
        }
    }
    Ok(out)
}
