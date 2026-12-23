//! 云端内置工具：market_search (Read) / market_install (Ask)。

use std::path::PathBuf;

use tauri::Manager;

use crate::agent_tools::{
    ToolAccess, ToolCall, ToolDescriptor, ToolKind, ToolOutput, ToolProvider,
};

use super::catalog::load_catalog;
use super::catalog_settings;
use super::install::{find_item, finish_install, prepare_install, InstallFields, InstallPrep};
use super::local::{merge_catalog, scan_local, InstallState};

pub fn builtin_descriptors() -> Vec<ToolDescriptor> {
    vec![
        ToolDescriptor {
            name: "market_search".into(),
            summary: "搜索能力目录中的 MCP / Skill".into(),
            detail: r#"{"type":"object","properties":{"query":{"type":"string","description":"名称或标签关键词"},"kind":{"type":"string","description":"mcp | skill | all"}},"required":[]}"#.into(),
            kind: ToolKind::Builtin,
            remote: false,
            access: ToolAccess::Read,
        },
        ToolDescriptor {
            name: "market_install".into(),
            summary: "从能力目录安装一项（落盘后保持停用）".into(),
            detail: r#"{"type":"object","properties":{"id":{"type":"string","description":"目录条目 id"},"fields":{"type":"object","description":"requires_user_fields 键值"},"roots":{"type":"string","description":"filesystem 授权目录"}},"required":["id"]}"#.into(),
            kind: ToolKind::Builtin,
            remote: false,
            access: ToolAccess::Ask,
        },
    ]
}

pub struct MarketToolsProvider {
    pub skills_dir: PathBuf,
    /// 生产路径必有；单测未挂 AppHandle 时工具报 `store_unavailable`。
    pub app: Option<tauri::AppHandle>,
}

impl ToolProvider for MarketToolsProvider {
    fn descriptors(&self) -> Vec<ToolDescriptor> {
        builtin_descriptors()
    }

    fn execute(&self, call: &ToolCall) -> Result<ToolOutput, String> {
        match call.name.as_str() {
            "market_search" => self.search(call),
            "market_install" => self.install(call),
            _ => Err("unknown_tool".into()),
        }
    }
}

impl MarketToolsProvider {
    fn app_data(&self) -> PathBuf {
        self.skills_dir
            .parent()
            .unwrap_or(self.skills_dir.as_path())
            .to_path_buf()
    }

    fn store(&self) -> Result<tauri::State<'_, crate::memory::MemoryStore>, String> {
        let app = self
            .app
            .as_ref()
            .ok_or_else(|| "store_unavailable".to_string())?;
        Ok(app.state())
    }

    fn search(&self, call: &ToolCall) -> Result<ToolOutput, String> {
        let query = call
            .args
            .get("query")
            .and_then(|v| v.as_str())
            .unwrap_or("")
            .to_lowercase();
        let kind = call
            .args
            .get("kind")
            .and_then(|v| v.as_str())
            .unwrap_or("all");
        let store = self.store()?;
        let (url, ttl) = {
            let conn = store.read_guard().map_err(|e| e.to_string())?;
            catalog_settings(&conn)
        };
        let loaded = load_catalog(&self.app_data(), false, url.as_deref(), ttl);
        let conn = store.read_guard().map_err(|e| e.to_string())?;
        let (mcps, skills) = scan_local(&conn, &self.skills_dir)?;
        let (merged, _) = merge_catalog(&loaded.catalog, &mcps, &skills);
        let mut lines = Vec::new();
        for m in merged {
            if kind != "all" && m.item.kind != kind {
                continue;
            }
            if !query.is_empty() {
                let hit = m.item.name.to_lowercase().contains(&query)
                    || m.item.summary.to_lowercase().contains(&query)
                    || m.item.id.to_lowercase().contains(&query)
                    || m.item.tags.iter().any(|t| t.to_lowercase().contains(&query));
                if !hit {
                    continue;
                }
            }
            lines.push(format!(
                "- {} ({}) · {} · {} · {}",
                m.item.id,
                m.item.kind,
                m.item.name,
                m.item.summary,
                state_label(m.state)
            ));
            if lines.len() >= 10 {
                break;
            }
        }
        let body = if lines.is_empty() {
            "没有匹配的能力目录条目。".into()
        } else {
            lines.join("\n")
        };
        Ok(ToolOutput {
            display: Vec::new(),
            summary: truncate(&body, 200),
            full: body,
            images: Vec::new(),
        })
    }

    fn install(&self, call: &ToolCall) -> Result<ToolOutput, String> {
        let id = call
            .args
            .get("id")
            .and_then(|v| v.as_str())
            .ok_or_else(|| "bad_args:id".to_string())?;
        let mut fields = InstallFields::new();
        if let Some(obj) = call.args.get("fields").and_then(|v| v.as_object()) {
            for (k, v) in obj {
                if let Some(s) = v.as_str() {
                    fields.insert(k.clone(), s.to_string());
                }
            }
        }
        if let Some(s) = call.args.get("roots").and_then(|v| v.as_str()) {
            fields.insert("roots".into(), s.into());
        }
        let store = self.store()?;
        let (url, ttl) = {
            let conn = store.read_guard().map_err(|e| e.to_string())?;
            catalog_settings(&conn)
        };
        let loaded = load_catalog(&self.app_data(), false, url.as_deref(), ttl);
        let item = find_item(&loaded.catalog.items, id)?.clone();
        let prep = prepare_install(&self.skills_dir, &item)?;
        let result = match prep {
            InstallPrep::Skill { .. } => {
                let conn = store.read_guard().map_err(|e| e.to_string())?;
                finish_install(&conn, &self.skills_dir, &item, &fields, prep)?
            }
            InstallPrep::Mcp => {
                let conn = store.write_guard().map_err(|e| e.to_string())?;
                finish_install(&conn, &self.skills_dir, &item, &fields, prep)?
            }
        };
        let msg = format!(
            "已安装 {}（{}），保持停用。请到设置 → 能力 启用。local_id={}",
            result.market_id, result.kind, result.local_id
        );
        Ok(ToolOutput {
            display: Vec::new(),
            summary: truncate(&msg, 200),
            full: msg,
            images: Vec::new(),
        })
    }
}

fn state_label(s: InstallState) -> &'static str {
    match s {
        InstallState::NotInstalled => "未安装",
        InstallState::InstalledDisabled => "已装·未启用",
        InstallState::InstalledEnabled => "已启用",
        InstallState::UpdateAvailable => "可更新",
        InstallState::LocalPresent => "本机已有",
    }
}

fn truncate(s: &str, max: usize) -> String {
    let mut t: String = s.chars().take(max).collect();
    if s.chars().count() > max {
        t.push('…');
    }
    t
}
