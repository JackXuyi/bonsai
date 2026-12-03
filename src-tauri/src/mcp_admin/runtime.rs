//! Agent kit assembly, audited execution, and dialogue cancel.

use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex, OnceLock, RwLock};

use rusqlite::Connection;

use crate::agent_tools::{
    format_args_summary, ApprovalDecision, ApprovalGate, ToolCall, ToolDescriptor, ToolKind,
    ToolOutput, ToolProvider,
};
use crate::memory::db;

use super::approval::{ApprovalBroker, AskFirstGate};
use super::state::{AgentState, SessionToolAllow};

/// Everything one chat turn needs: providers (MCP servers + skills) and the
/// approval gate. Built per turn from managed state; empty providers ⇒ the
/// pipeline stays fully out of the turn (legacy behavior).
pub struct AgentKit {
    pub providers: Vec<Box<dyn ToolProvider>>,
    pub gate: Box<dyn ApprovalGate>,
    /// 权限三档的 ask 档专用门（plan-task-card v0.2 §6）：write 工具
    /// 无视全局 approval_mode 强制走它——「危险动作审批覆盖率 100%」。
    /// 无 AppHandle 时（headless/单测）它拒绝一切（沉默不得变成同意）。
    pub ask_gate: Box<dyn ApprovalGate>,
    /// 任务卡外壳（v12 §8）：云端循环创建 task 后写入，审计行随之关联
    /// `tool_calls.task_id`。本地/无任务路径恒 None。
    pub task_id: Mutex<Option<String>>,
    pub prompt_trace: Mutex<Vec<String>>,
    /// 引擎型 skill 包（plan-summary-skill）：summary.rs 在命中总结意图时
    /// 定向取用。它们不进 `providers`——两个包会占满 SIMULTANEOUS_SKILLS，
    /// 把用户自己的 skill 挤掉。
    pub engine_skills: Vec<crate::skill::SkillPack>,
    /// 轮内工具结果缓存（plan-tool-cache v2）：随 kit 生、随 kit 死——
    /// `build_agent_kit` 每轮新建，调用结束即弃。只对 Read 档生效，
    /// 详见 `crate::tool_cache`。
    pub tool_cache: crate::tool_cache::TurnToolCache,
    /// 正文分页缓存（plan-tool-result-paging）：键不含 offset；续读不重抓/重跑。
    pub body_cache: crate::tool_paging::TurnBodyCache,
    /// T4 取消标志：与全局 `CANCEL_FLAGS` 中 task_id 对应的 Arc 共享，
    /// `dialogue_cancel` 命令置 true，云端循环每轮/每步前检查。默认独立
    /// 标志（无任务/本地路径永不取消）。
    pub canceled: Arc<AtomicBool>,
    /// 本轮会话。空字符串表示单测未绑定，不写 `model_log`。
    pub session_id: String,
    /// `standard` 或 `read_only`。执行入口再查一次。
    pub tool_preset: String,
    /// Composer `/` 点名、已通过校验的包。引擎在模型开口前 `skill_load`。
    pub pinned_packs: Vec<crate::skill::SkillPack>,
    /// 已连接 MCP 服务器的 instructions，已截断并包上 untrusted。
    pub mcp_instructions: String,
    /// 本轮应用工作区根（plan-task-delivery M0）；用于 fs_write 免 Ask。
    pub app_workspace: Option<std::path::PathBuf>,
    /// 会话运行模式 ask|plan|do（plan-task-delivery M1）。
    pub run_mode: String,
}

/// T4 取消注册表：task_id → 取消标志。命令与执行循环跨线程共享同一个
/// Arc<AtomicBool>。用 OnceLock + RwLock（Rust 1.77 无 LazyLock；沿
/// llm_admin.rs 的 OnceLock 先例）。生命周期由循环收尾时 unregister 清理。
static CANCEL_FLAGS: OnceLock<RwLock<std::collections::HashMap<String, Arc<AtomicBool>>>> =
    OnceLock::new();

fn cancel_registry() -> &'static RwLock<std::collections::HashMap<String, Arc<AtomicBool>>> {
    CANCEL_FLAGS.get_or_init(|| RwLock::new(std::collections::HashMap::new()))
}

/// 开卡时注册取消标志，返回该 task 的共享 Arc。
pub fn register_cancel(task_id: &str) -> Arc<AtomicBool> {
    let flag = Arc::new(AtomicBool::new(false));
    if let Ok(mut m) = cancel_registry().write() {
        m.insert(task_id.to_string(), flag.clone());
    }
    flag
}

/// 收尾时注销，防止注册表随任务数无限增长。
pub fn unregister_cancel(task_id: &str) {
    if let Ok(mut m) = cancel_registry().write() {
        m.remove(task_id);
    }
}

/// Tauri 命令：前端「停止」按钮调用；task_id 不存在时静默 OK（幂等）。
#[tauri::command]
pub fn dialogue_cancel(task_id: String) -> Result<(), String> {
    if let Ok(m) = cancel_registry().read() {
        if let Some(flag) = m.get(&task_id) {
            flag.store(true, Ordering::SeqCst);
        }
    }
    Ok(())
}

#[cfg(test)]
pub fn cancel_requested(flag: &Arc<AtomicBool>) -> bool {
    flag.load(Ordering::SeqCst)
}

impl AgentKit {
    pub fn empty() -> Self {
        AgentKit {
            providers: Vec::new(),
            gate: Box::new(crate::agent_tools::AutoAllowGate),
            ask_gate: Box::new(AskFirstGate::new(
                Arc::new(ApprovalBroker::default()),
                None,
                Arc::new(SessionToolAllow::default()),
            )),
            task_id: Mutex::new(None),
            prompt_trace: Mutex::new(Vec::new()),
            engine_skills: Vec::new(),
            tool_cache: crate::tool_cache::TurnToolCache::new(),
            body_cache: crate::tool_paging::TurnBodyCache::new(),
            canceled: Arc::new(AtomicBool::new(false)),
            session_id: String::new(),
            tool_preset: "standard".into(),
            pinned_packs: Vec::new(),
            mcp_instructions: String::new(),
            app_workspace: None,
            run_mode: "do".into(),
        }
    }

    pub fn has_capabilities(&self) -> bool {
        !self.providers.is_empty()
    }

    /// Skill descriptors in **provider pack order** (plan-skill-slash pin
    /// order). Unlike `catalog_all`, this does not sort by name — so `/`
    /// pin sequence survives into `skill_section`.
    pub fn skill_descriptors(&self) -> Vec<ToolDescriptor> {
        let mut out = Vec::new();
        for p in &self.providers {
            for d in p.descriptors() {
                if d.kind == ToolKind::Skill {
                    out.push(d);
                }
            }
        }
        out
    }

    /// Full descriptor catalog, sorted, UNtruncated. The whitelist / label
    /// lookups use this: the ≤100 display cap must not execution-bar tail
    /// tools (any tool past the cap that the model names anyway must stay
    /// callable).
    pub fn catalog_all(&self) -> Vec<ToolDescriptor> {
        let mut all = Vec::new();
        for p in &self.providers {
            all.extend(p.descriptors());
        }
        all.sort_by(|a, b| a.name.cmp(&b.name));
        all
    }

    /// Flat descriptor catalog (≤100, stable order) for the level-0 prompt.
    /// spec-s3 的 20→100 放宽见 name_catalog 注释（2026-11-20 裁决）。
    pub fn catalog(&self) -> Vec<ToolDescriptor> {
        let mut all = self.catalog_all();
        all.truncate(100);
        all
    }

    pub fn trace(&self, line: String) {
        if let Ok(mut v) = self.prompt_trace.lock() {
            v.push(line);
        }
    }

    pub fn trace_ref(&self) -> String {
        self.prompt_trace
            .lock()
            .map(|v| {
                if v.is_empty() {
                    "no-selection".to_string()
                } else {
                    crate::agent_tools::clip_chars(&v.join(" | "), 200)
                }
            })
            .unwrap_or_else(|_| "no-selection".into())
    }
}

/// Find which provider owns a tool name (search in catalog order).
fn find_owner<'a>(
    kit: &'a AgentKit,
    name: &str,
) -> Option<(usize, &'a dyn ToolProvider, ToolDescriptor)> {
    for (idx, p) in kit.providers.iter().enumerate() {
        for d in p.descriptors() {
            if d.name == name {
                return Some((idx, p.as_ref(), d));
            }
        }
    }
    None
}

/// 任务卡关联（v12）：kit.task_id 的只读快照，audit 行落库用。
fn kit_task_id(kit: &AgentKit) -> Option<String> {
    kit.task_id.lock().ok().and_then(|g| g.clone())
}

fn body_label_for(name: &str, base_args: &serde_json::Value, out: &ToolOutput) -> String {
    match name {
        "fs_read" => base_args
            .get("path")
            .and_then(|v| v.as_str())
            .unwrap_or("文件")
            .to_string(),
        "web_fetch" => base_args
            .get("url")
            .and_then(|v| v.as_str())
            .unwrap_or("网页")
            .to_string(),
        "shell_exec" => "命令输出".into(),
        "skill_load" => base_args
            .get("name")
            .and_then(|v| v.as_str())
            .unwrap_or("技能")
            .to_string(),
        "mcp_resource_read" => format!(
            "MCP 资源 {}:{}",
            base_args
                .get("server")
                .and_then(|v| v.as_str())
                .unwrap_or("?"),
            base_args
                .get("uri")
                .and_then(|v| v.as_str())
                .unwrap_or("?")
        ),
        _ => {
            if out.summary.lines().next().unwrap_or("").starts_with('【') {
                name.to_string()
            } else {
                format!("工具 {name}")
            }
        }
    }
}

/// Execute a validated call through the gate + provider, fully audited.
/// The store lock is held ONLY for audit-row writes and for providers that
/// declare `needs_conn()` — MCP subprocess execution (up to ~10s timeout)
/// runs conn-less so a slow tool never blocks other store consumers
/// (2026-11-20 lock-narrowing).
pub fn execute_audited(
    store: &crate::memory::MemoryStore,
    kit: &AgentKit,
    name: &str,
    args: serde_json::Value,
) -> Result<ToolOutput, String> {
    let (_idx, provider, descriptor) =
        find_owner(kit, name).ok_or_else(|| "unknown_tool".to_string())?;
    let args_summary = format_args_summary(name, &args);
    log::debug!(
        "agent_tool_call: tool={} kind={} args={} trace={}",
        name,
        descriptor.kind.as_str(),
        args_summary,
        kit.trace_ref()
    );
    // Strict-args validation (plan §3.3): parameter validation BEFORE the
    // gate — garbage from a small model never reaches approval or execution.
    let started = std::time::Instant::now();
    if let Err(reason) = crate::agent_tools::validate_args(&descriptor.detail, &args) {
        audit_log(
            store,
            descriptor.kind.as_str(),
            &descriptor.name,
            "error",
            &reason,
            Some(&args_summary),
            Some(kit.trace_ref().as_str()),
            descriptor.remote,
            Some(started.elapsed().as_millis() as i64),
            kit_task_id(kit).as_deref(),
        );
        return Err(reason);
    }
    let call = ToolCall {
        name: name.to_string(),
        args,
    };
    // 正文分页续读（plan-tool-result-paging）：offset>0 且本轮已缓存全文 →
    // 只切段，不重跑/重抓（含 Ask 档 shell_exec，避免命令再执行）。
    if crate::tool_paging::is_body_paging_tool(name, descriptor.kind) {
        let (offset, max_chars) = crate::tool_paging::paging_args(&call.args);
        if offset > 0 {
            let base = crate::tool_paging::strip_paging_args(&call.args);
            let key = crate::tool_paging::body_cache_key(name, &base);
            if let Some((text, label, untrusted)) = kit.body_cache.get(&key) {
                let out = crate::tool_paging::page_tool_output(
                    name, &text, &untrusted, &label, &base, offset, max_chars,
                );
                audit_log(
                    store,
                    descriptor.kind.as_str(),
                    &descriptor.name,
                    "ok",
                    "body_page_hit",
                    Some(&args_summary),
                    Some(kit.trace_ref().as_str()),
                    descriptor.remote,
                    Some(started.elapsed().as_millis() as i64),
                    kit_task_id(kit).as_deref(),
                );
                log_model_tool(store, kit, name, &args_summary, &out.summary, true);
                return Ok(out);
            }
            // 命令输出不能靠再跑一遍续读；缓冲被挤掉就让模型不带 offset 重开。
            if name == "shell_exec" {
                let reason =
                    "body_page_expired:这段输出的缓冲已失效，请不带 offset 重新执行命令";
                audit_log(
                    store,
                    descriptor.kind.as_str(),
                    &descriptor.name,
                    "error",
                    "body_page_expired",
                    Some(&args_summary),
                    Some(kit.trace_ref().as_str()),
                    descriptor.remote,
                    Some(started.elapsed().as_millis() as i64),
                    kit_task_id(kit).as_deref(),
                );
                log_model_tool(store, kit, name, &args_summary, reason, false);
                return Err(reason.into());
            }
        }
    }
    // 权限三档（plan-task-card v0.2 §6）：forbidden 永拒（不进审批）；
    // ask 档无视全局 approval_mode 强制走 ask_gate；read 走全局门。
    if descriptor.access == crate::agent_tools::ToolAccess::Forbidden {
        audit_log(
            store,
            descriptor.kind.as_str(),
            &descriptor.name,
            "denied",
            "forbidden_tool",
            Some(&args_summary),
            Some(kit.trace_ref().as_str()),
            descriptor.remote,
            Some(started.elapsed().as_millis() as i64),
            kit_task_id(kit).as_deref(),
        );
        return Err("forbidden".into());
    }
    // plan-task-delivery M0：应用工作区内 fs_write 新建免 Ask；用户 root 仍 Ask。
    // 免审批只换门，不把访问级别改成 Read，read_only 仍按原始级别拒绝。
    let skip_ask = descriptor.name == "fs_write"
        && crate::filetools::write_skips_ask(kit.app_workspace.as_deref(), &call.args);
    if kit.tool_preset == crate::mount::PRESET_READ_ONLY
        && descriptor.access != crate::agent_tools::ToolAccess::Read
    {
        audit_log(
            store,
            descriptor.kind.as_str(),
            &descriptor.name,
            "denied",
            "read_only",
            Some(&args_summary),
            Some(kit.trace_ref().as_str()),
            descriptor.remote,
            Some(started.elapsed().as_millis() as i64),
            kit_task_id(kit).as_deref(),
        );
        return Err("forbidden".into());
    }
    let gate: &dyn ApprovalGate =
        if descriptor.access == crate::agent_tools::ToolAccess::Ask && !skip_ask {
            kit.ask_gate.as_ref()
        } else {
            kit.gate.as_ref()
        };
    let decision = gate.check(&call, &descriptor.name, descriptor.remote);
    if decision == ApprovalDecision::Deny {
        audit_log(
            store,
            descriptor.kind.as_str(),
            &descriptor.name,
            "denied",
            "denied_by_gate",
            Some(&args_summary),
            Some(kit.trace_ref().as_str()),
            descriptor.remote,
            Some(started.elapsed().as_millis() as i64),
            kit_task_id(kit).as_deref(),
        );
        return Err("denied".into());
    }
    let gate_status = if descriptor.access == crate::agent_tools::ToolAccess::Ask && !skip_ask {
        "asked_allowed"
    } else if descriptor.remote {
        "auto_allowed_remote"
    } else {
        "auto_allowed"
    };
    // 轮内缓存（plan-tool-cache v2）：Read 档在 gate 照常通过后查本轮
    // 记忆——同 (tool, args) 的第二次调用不再真执行，但 gate/审批语义
    // 零绕过。Ask/Forbidden 永不读缓存（每次执行都要见 gate）。
    if descriptor.access == crate::agent_tools::ToolAccess::Read {
        if let Some(out) = kit.tool_cache.get(name, &call.args) {
            audit_log(
                store,
                descriptor.kind.as_str(),
                &descriptor.name,
                "ok",
                "cache_hit",
                Some(&args_summary),
                Some(kit.trace_ref().as_str()),
                descriptor.remote,
                Some(started.elapsed().as_millis() as i64),
                kit_task_id(kit).as_deref(),
            );
            log_model_tool(store, kit, name, &args_summary, &out.summary, true);
            return Ok(out);
        }
    }
    let result = if provider.needs_conn() {
        let conn = store
            .write_guard()
            .map_err(|_| "store_poisoned".to_string())?;
        provider.execute_with_conn(&conn, &call)
    } else {
        provider.execute_cancellable(&call, &kit.canceled)
    };
    let duration = Some(started.elapsed().as_millis() as i64);
    match result {
        Ok(mut out) => {
            // 写/Ask 成功先清两级缓存（写后读必须新鲜）。
            // 清完再放入本次正文，shell_exec 的输出才能被 offset 续读。
            if descriptor.access != crate::agent_tools::ToolAccess::Read {
                kit.tool_cache.clear();
                kit.body_cache.clear();
            }
            // Mode A：缓存全文；超默认窗或显式 offset 时（非 fs_read）统一切段。
            // 短结果保持 provider 原文，避免把「杭州多云」包成脚手架。
            if crate::tool_paging::is_body_paging_tool(name, descriptor.kind) {
                let body = if !out.full.trim().is_empty() {
                    out.full.clone()
                } else {
                    out.summary.clone()
                };
                if !body.trim().is_empty() {
                    let base = crate::tool_paging::strip_paging_args(&call.args);
                    let key = crate::tool_paging::body_cache_key(name, &base);
                    let (offset, max_chars) = crate::tool_paging::paging_args(&call.args);
                    let untrusted = crate::tool_paging::default_untrusted_for(name).to_string();
                    let label = body_label_for(name, &base, &out);
                    kit.body_cache
                        .put(&key, body.clone(), label.clone(), untrusted.clone());
                    out.full = body.clone();
                    let long = body.chars().count() > crate::tool_paging::PAGE_BODY_DEFAULT;
                    if name != "fs_read" && (offset > 0 || long) {
                        out = crate::tool_paging::page_tool_output(
                            name, &body, &untrusted, &label, &base, offset, max_chars,
                        );
                    }
                }
            }
            // P4-3：外部/工具正文含注入特征 → 降级声明 + security 留痕（E1）。
            let (summary, hit) = crate::injection::degrade_if_injection(&out.summary);
            out.summary = summary;
            let result_detail = if let Some(pattern) = hit {
                if let Ok(conn) = store.write_guard() {
                    crate::injection::record_flag(&conn, name, pattern);
                }
                "ok_injection_flagged"
            } else {
                gate_status
            };
            audit_log(
                store,
                descriptor.kind.as_str(),
                &descriptor.name,
                "ok",
                result_detail,
                Some(&args_summary),
                Some(kit.trace_ref().as_str()),
                descriptor.remote,
                duration,
                kit_task_id(kit).as_deref(),
            );
            log_model_tool(store, kit, name, &args_summary, &out.summary, true);
            // Read 成功入轮内缓存。非 Read 已在上面清过。
            if descriptor.access == crate::agent_tools::ToolAccess::Read {
                kit.tool_cache.put(name, &call.args, out.clone());
            }
            Ok(out)
        }
        Err(e) => {
            let status = if e.contains("mcp_timeout") {
                "mcp_timeout"
            } else if e.contains("mcp_unreachable") {
                "mcp_unreachable"
            } else if e == "unsupported" {
                "unsupported"
            } else {
                "error"
            };
            audit_log(
                store,
                descriptor.kind.as_str(),
                &descriptor.name,
                if status == "mcp_unreachable" {
                    "unavailable"
                } else {
                    "error"
                },
                status,
                Some(&args_summary),
                Some(kit.trace_ref().as_str()),
                descriptor.remote,
                duration,
                kit_task_id(kit).as_deref(),
            );
            log_model_tool(store, kit, name, &args_summary, &e, false);
            Err(e)
        }
    }
}

fn log_model_tool(
    store: &crate::memory::MemoryStore,
    kit: &AgentKit,
    name: &str,
    args_summary: &str,
    result_summary: &str,
    ok: bool,
) {
    if kit.session_id.is_empty() {
        return;
    }
    if let Ok(conn) = store.write_guard() {
        let _ = crate::memory::db::append_tool(
            &conn,
            &kit.session_id,
            name,
            args_summary,
            result_summary,
            ok,
        );
    }
}

/// One audit row under a short-lived lock. Audit failures never fail the
/// call itself (same semantics as the previous inline `.ok()` writes).
#[allow(clippy::too_many_arguments)]
fn audit_log(
    store: &crate::memory::MemoryStore,
    kind: &str,
    name: &str,
    outcome: &str,
    detail: &str,
    args_summary: Option<&str>,
    trace: Option<&str>,
    remote: bool,
    duration_ms: Option<i64>,
    task_id: Option<&str>,
) {
    let Ok(conn) = store.write_guard() else {
        log::warn!("audit_log: store lock poisoned — row dropped");
        return;
    };
    db::log_agent_tool_call(
        &conn,
        kind,
        name,
        outcome,
        detail,
        args_summary,
        trace,
        remote,
        duration_ms,
        task_id,
    )
    .ok();
}

/// Build the turn's kit from the mount table (plan-agent-seams M0).
///
/// `cloud`：当前回合是否具备云端 function calling。本地除记忆/感知外不挂载。
/// `pinned_skill_ids`：Composer `/` 点名；非空则引擎预调 `skill_load`。
pub fn build_agent_kit(
    conn: &Connection,
    state: &AgentState,
    user_text: &str,
    calendar_access: crate::calendar::CalendarAccess,
    cloud: bool,
    pinned_skill_ids: &[String],
    session_id: &str,
) -> AgentKit {
    crate::mount::assemble(
        conn,
        state,
        user_text,
        calendar_access,
        cloud,
        pinned_skill_ids,
        session_id,
    )
}
