//! Descriptors, ToolProvider, and Tauri commands.
use std::path::{Path, PathBuf};

use rusqlite::Connection;

use crate::agent_tools::{
    ToolAccess, ToolCall, ToolDescriptor, ToolKind, ToolOutput, ToolProvider,
};

use super::caps::*;
use super::mutate::{fs_copy, fs_delete, fs_move, fs_write};
use super::read::{fs_list, fs_read, fs_search};

// ---------------------------------------------------------------- descriptors

fn read_schema(extra: &str) -> String {
    format!(
        r#"{{"type":"object","properties":{{"path":{{"type":"string","description":"绝对路径，先由 fs_search/fs_list 获得；省略时作用于全部授权目录"}}{extra}}}}}"#
    )
}

/// 设置页「内置工具」清单与模型视图共用的单源（plan §3.5：不漂移）。
pub fn builtin_descriptors() -> Vec<ToolDescriptor> {
    vec![
        ToolDescriptor {
            name: "fs_search".into(),
            summary: "在授权目录内按文件名或内容搜索文件（含一层子目录，只读）".into(),
            detail: r#"{"type":"object","properties":{"query":{"type":"string","description":"搜索关键词，匹配文件名或文本内容"},"path":{"type":"string","description":"可选，限定某个授权目录（绝对路径）"}},"required":["query"]}"#.into(),
            kind: ToolKind::Builtin,
            remote: false,
            access: ToolAccess::Read,
        },
        ToolDescriptor {
            name: "fs_list".into(),
            summary: "列出授权目录（或其中某个子目录）的直接内容（只读）".into(),
            detail: read_schema(""),
            kind: ToolKind::Builtin,
            remote: false,
            access: ToolAccess::Read,
        },
        ToolDescriptor {
            name: "fs_read".into(),
            summary: "读取授权目录内的文本文件（≤512KB）或 PDF 文本层（≤8MB/40页，无 OCR）；长内容自动分段并附大纲，用 offset 继续读".into(),
            detail: r#"{"type":"object","properties":{"path":{"type":"string","description":"要读取的文件的绝对路径（文本或 .pdf）"},"offset":{"type":"integer","description":"可选，从第 N 个字符开始读（首次读省略；文件较长时按返回提示传 offset 继续读）"},"max_chars":{"type":"integer","description":"可选，本次最多返回的字符数（默认 4000，上限 8000）"}},"required":["path"]}"#.into(),
            kind: ToolKind::Builtin,
            remote: false,
            access: ToolAccess::Read,
        },
        ToolDescriptor {
            name: "fs_write".into(),
            summary: "在授权目录内新建文本文件（不覆盖已有文件，每次写入前会询问）".into(),
            detail: r#"{"type":"object","properties":{"path":{"type":"string","description":"新文件的绝对路径（父目录必须已存在）"},"content":{"type":"string","description":"要写入的 UTF-8 文本，≤512KB"}},"required":["path","content"]}"#.into(),
            kind: ToolKind::Builtin,
            remote: false,
            access: ToolAccess::Ask,
        },
        ToolDescriptor {
            name: "fs_copy".into(),
            summary: "在授权目录内复制文件到新路径（不覆盖、不处理目录，每次复制前会询问）".into(),
            detail: r#"{"type":"object","properties":{"from":{"type":"string","description":"源文件绝对路径（须已存在，不能是目录）"},"to":{"type":"string","description":"目标绝对路径（父目录须已存在，且目标不能已存在）"}},"required":["from","to"]}"#.into(),
            kind: ToolKind::Builtin,
            remote: false,
            access: ToolAccess::Ask,
        },
        ToolDescriptor {
            name: "fs_move".into(),
            summary: "在授权目录内移动或改名文件（不覆盖、不处理目录，每次移动前会询问）".into(),
            detail: r#"{"type":"object","properties":{"from":{"type":"string","description":"源文件绝对路径（须已存在，不能是目录）"},"to":{"type":"string","description":"目标绝对路径（父目录须已存在，且目标不能已存在）"}},"required":["from","to"]}"#.into(),
            kind: ToolKind::Builtin,
            remote: false,
            access: ToolAccess::Ask,
        },
        ToolDescriptor {
            name: "fs_delete".into(),
            summary: "删除授权目录内的单个文件（不删目录、不递归，每次删除前会询问）".into(),
            detail: r#"{"type":"object","properties":{"path":{"type":"string","description":"要删除的文件的绝对路径（须已存在，不能是目录）"}},"required":["path"]}"#.into(),
            kind: ToolKind::Builtin,
            remote: false,
            access: ToolAccess::Ask,
        },
        super::edit::descriptor(),
    ]
}

// ---------------------------------------------------------------- provider

/// 挂载条件（build_agent_kit）：总开关开 && roots 非空。roots 是构建时的
/// settings 快照——用户移除目录后下一轮生效，无需失效机制。
pub struct FileToolsProvider {
    roots: Vec<PathBuf>,
    cloud_read: bool,
}

impl FileToolsProvider {
    pub fn new(roots: Vec<PathBuf>, cloud_read: bool) -> Self {
        Self { roots, cloud_read }
    }
}

impl ToolProvider for FileToolsProvider {
    fn descriptors(&self) -> Vec<ToolDescriptor> {
        builtin_descriptors()
    }

    fn execute(&self, call: &ToolCall) -> Result<ToolOutput, String> {
        match call.name.as_str() {
            "fs_search" => fs_search(&self.roots, &call.args).map_err(|e| e.to_string()),
            "fs_list" => fs_list(&self.roots, &call.args).map_err(|e| e.to_string()),
            "fs_read" => {
                fs_read(&self.roots, self.cloud_read, &call.args).map_err(|e| e.to_string())
            }
            "fs_write" => fs_write(&self.roots, &call.args).map_err(|e| e.to_string()),
            "fs_copy" => fs_copy(&self.roots, &call.args).map_err(|e| e.to_string()),
            "fs_move" => fs_move(&self.roots, &call.args).map_err(|e| e.to_string()),
            "fs_delete" => fs_delete(&self.roots, &call.args).map_err(|e| e.to_string()),
            "fs_edit" => super::edit::fs_edit(&self.roots, &call.args).map_err(|e| e.to_string()),
            _ => Err("unsupported".into()),
        }
    }
}

// ---------------------------------------------------------------- commands

#[derive(serde::Serialize)]
pub struct FsStatus {
    pub enabled: bool,
    pub roots: Vec<String>,
    pub cloud_read: bool,
}

fn status(conn: &Connection) -> FsStatus {
    FsStatus {
        enabled: fs_enabled(conn),
        roots: load_roots(conn)
            .iter()
            .map(|p| p.display().to_string())
            .collect(),
        cloud_read: cloud_read_enabled(conn),
    }
}

pub(crate) fn set_flag(conn: &Connection, key: &str, value: bool) -> Result<(), String> {
    crate::memory::db::set_setting(conn, key, if value { "1" } else { "0" })
        .map_err(|e| e.to_string())
}

#[tauri::command]
pub fn fs_status(store: tauri::State<'_, crate::memory::MemoryStore>) -> Result<FsStatus, String> {
    let conn = store.inner().write_guard().map_err(|e| e.to_string())?;
    Ok(status(&conn))
}

#[tauri::command]
pub fn fs_set_config(
    store: tauri::State<'_, crate::memory::MemoryStore>,
    enabled: Option<bool>,
    cloud_read: Option<bool>,
) -> Result<FsStatus, String> {
    let conn = store.inner().write_guard().map_err(|e| e.to_string())?;
    if let Some(v) = enabled {
        set_flag(&conn, SETTING_ENABLED, v)?;
    }
    if let Some(v) = cloud_read {
        set_flag(&conn, SETTING_CLOUD_READ, v)?;
    }
    Ok(status(&conn))
}

#[tauri::command]
pub fn fs_root_add(
    store: tauri::State<'_, crate::memory::MemoryStore>,
    path: String,
) -> Result<FsStatus, String> {
    let conn = store.inner().write_guard().map_err(|e| e.to_string())?;
    fs_root_add_inner(&conn, &path)?;
    Ok(status(&conn))
}

/// conn 级实现（单测直调，不经过 tauri State）。
pub(crate) fn fs_root_add_inner(conn: &Connection, path: &str) -> Result<(), String> {
    let mut roots = load_roots(conn);
    let p = PathBuf::from(path);
    if !p.is_absolute() || !p.is_dir() {
        return Err("fs_bad_root:必须是已存在的目录".into());
    }
    let canon = p.canonicalize().map_err(|e| e.to_string())?;
    let canon_str = canon.display().to_string();
    if roots.iter().any(|r| r.display().to_string() == canon_str) {
        return Ok(()); // 幂等：重复添加不报错
    }
    if roots.len() >= MAX_ROOTS {
        return Err(format!("fs_roots_max:最多 {MAX_ROOTS} 个目录"));
    }
    // 嵌套 root 不收：子目录被父目录覆盖，徒增审计噪音。
    if roots
        .iter()
        .any(|r| canon.starts_with(r) || r.starts_with(&canon))
    {
        return Err("fs_roots_nested:与已有目录存在包含关系，无需重复授权".into());
    }
    roots.push(canon);
    save_roots(conn, &roots)
}

#[tauri::command]
pub fn fs_root_remove(
    store: tauri::State<'_, crate::memory::MemoryStore>,
    path: String,
) -> Result<FsStatus, String> {
    let conn = store.inner().write_guard().map_err(|e| e.to_string())?;
    fs_root_remove_inner(&conn, &path)?;
    Ok(status(&conn))
}

pub(crate) fn fs_root_remove_inner(conn: &Connection, path: &str) -> Result<(), String> {
    let mut roots = load_roots(conn);
    let before = roots.len();
    // 存的是 canonical 路径（macOS temp 是 /var → /private/var 的 symlink），
    // 传入路径先 canonicalize 再匹配；匹配不到再回退原样比较。
    let canon_path = Path::new(path)
        .canonicalize()
        .map(|c| c.display().to_string())
        .unwrap_or_else(|_| path.to_string());
    roots.retain(|r| {
        let r_str = r.display().to_string();
        r_str != canon_path && r_str != path
    });
    if roots.len() == before {
        return Err("fs_root_unknown:目录不在授权列表里".into());
    }
    save_roots(conn, &roots)?;
    let _ = conn.execute(
        "UPDATE sessions SET workspace = NULL WHERE workspace = ?1 OR workspace = ?2",
        rusqlite::params![canon_path, path],
    );
    Ok(())
}

/// 系统目录选择器（plan §3.6：不接受手输路径）。None = 用户取消。
/// 前端拿到路径后必须再走 fs_root_add 做校验/去重/上限——这里只负责选。
#[tauri::command]
pub async fn fs_pick_directory() -> Result<Option<String>, String> {
    let picked = rfd::AsyncFileDialog::new()
        .set_title("选择允许阿盆读写的目录")
        .pick_folder()
        .await
        .map(|handle| handle.path().display().to_string());
    Ok(picked)
}
