//! Window material collection for summary prompts / fallback.
use chrono::{DateTime, Local};
use rusqlite::Connection;

use crate::agent_tools::ToolProvider;
use crate::memory::db;

use super::intent::intent;
use super::window::{window, Window};
use super::SummaryKind;


/// Everything one summary may talk about, already bounded.
#[derive(Debug, Clone)]
pub struct Digest {
    pub kind: SummaryKind,
    pub window: Window,
    /// User utterances, oldest → newest, deduped and capped.
    pub turns: Vec<String>,
    /// Whole-window dialogue transcript via the memory_search provider:
    /// `(local stamp, who, clipped content)` oldest first, both sides of the
    /// chat. This is what the model actually reads; `turns` only feeds counts.
    pub dialogue: Vec<(String, String, String)>,
    /// The provider's `full` JSON — the unified tool call's trace return,
    /// byte-identical to what a real memory_search call records.
    pub recall_full: String,
    /// Facts learned inside the window (content only).
    pub facts: Vec<String>,
    pub perceived: usize,
    pub clipboards: usize,
    pub downloads: usize,
    pub apps: Vec<(String, usize)>,
    pub stats: db::WindowStats,
}

impl Digest {
    pub fn is_empty(&self) -> bool {
        self.dialogue.is_empty()
            && self.facts.is_empty()
            && self.perceived == 0
            && self.stats.predictions_asked == 0
            && self.stats.relationship_days == 0
    }

    /// The material block. Counts are exact; content is clipped so a chatty
    /// week cannot blow the prompt budget.
    pub fn material(&self) -> String {
        let mut out = String::new();
        // 对话记录：memory_search 整窗召回的原文，带时间与说话人。
        out.push_str(&format!(
            "- 对话记录（{} 条，最早在前）：\n",
            self.dialogue.len()
        ));
        for (stamp, who, content) in self
            .dialogue
            .iter()
            .rev()
            .take(self.kind.dialogue_sample())
            .rev()
        {
            out.push_str(&format!("  · {stamp} {who}：{content}\n"));
        }
        if !self.facts.is_empty() {
            out.push_str(&format!("- 新记住的事：{} 件\n", self.facts.len()));
            for f in self.facts.iter().take(self.kind.fact_sample()) {
                out.push_str(&format!("  · {f}\n"));
            }
        }
        if self.perceived > 0 {
            let mut line = format!(
                "- 屏幕动静：{} 条（剪贴板 {} · 下载 {}",
                self.perceived, self.clipboards, self.downloads
            );
            if !self.apps.is_empty() {
                let apps: Vec<String> = self.apps.iter().map(|(a, n)| format!("{a}×{n}")).collect();
                line.push_str(&format!(" · 常用 {}", apps.join("、")));
            }
            line.push_str("）\n");
            out.push_str(&line);
        }
        if !self.stats.tools.is_empty() {
            let tools: Vec<String> = self
                .stats
                .tools
                .iter()
                .map(|(n, c)| format!("{n}×{c}"))
                .collect();
            out.push_str(&format!("- 用过工具：{}\n", tools.join("、")));
        }
        if self.stats.predictions_asked > 0 {
            out.push_str(&format!(
                "- 猜你心思：问了 {} 次，命中 {} 次，没猜中 {} 次\n",
                self.stats.predictions_asked,
                self.stats.predictions_hit,
                self.stats.predictions_miss
            ));
        }
        if self.stats.relationship_days > 0 {
            out.push_str(&format!(
                "- 关系线：{} 天有记录，区间得分 {}（在场/猜中 +1，猜错 −1）\n",
                self.stats.relationship_days, self.stats.relationship_score
            ));
        }
        out
    }
}

fn clip(s: &str, max: usize) -> String {
    let trimmed = s.trim();
    if trimmed.chars().count() <= max {
        return trimmed.to_string();
    }
    let cut: String = trimmed.chars().take(max).collect();
    format!("{cut}…")
}

/// Aggregate the window. One event scan; the three rollups come from db.
pub fn collect(conn: &Connection, kind: SummaryKind, now: DateTime<Local>) -> Digest {
    collect_in(conn, kind, window(kind, now))
}

/// Same as [`collect`], but the caller owns the window — used by the dialogue
/// route, where the user's own words may pin a specific date (`20 日的日报`).
pub fn collect_in(conn: &Connection, kind: SummaryKind, w: Window) -> Digest {
    let events = db::events_in_window(conn, &w.start_iso, &w.end_iso).unwrap_or_default();

    let mut perceived = 0usize;
    let mut clipboards = 0usize;
    let mut downloads = 0usize;
    let mut apps: Vec<(String, usize)> = Vec::new();

    for ev in &events {
        let content = ev.content.trim();
        // 对话原文不在这里取——统一走 memory_search provider（见下），
        // 事件循环只负责感知计数；派生状态走 window_stats。
        if ev.kind == "perception" {
            perceived += 1;
            if content.starts_with("clipboard: ") {
                clipboards += 1;
            } else if content.starts_with("download: ") {
                downloads += 1;
            } else if let Some(name) = content.strip_prefix("app: ") {
                let name = name.to_string();
                match apps.iter_mut().find(|(a, _)| *a == name) {
                    Some((_, n)) => *n += 1,
                    None => apps.push((name, 1)),
                }
            }
        }
    }

    // 第 2 步统一成一次工具调用（用户裁决 2026-11-22「不要维护两套」）：
    // 走 memory_search provider 的正式入口——与云端 tool_calls / 本地强制
    // 召回同一段执行代码，args 契约 = 显式日期窗整窗扫描；trace 返回直接
    // 用 provider 的 full JSON，形状永不漂移。本地路径同样成立：调用方是
    // 引擎，不是模型。
    let call = crate::agent_tools::ToolCall {
        name: "memory_search".into(),
        args: serde_json::json!({
            "date_from": w.start_day(),
            "date_to": w.end_day(),
        }),
    };
    let out = crate::memory_search::MemorySearchProvider
        .execute_with_conn(conn, &call)
        .unwrap_or(crate::agent_tools::ToolOutput {
            display: Vec::new(),
            summary: String::new(),
            full: "{}".into(),
                    images: Vec::new(),
        });
    let parsed: serde_json::Value =
        serde_json::from_str(&out.full).unwrap_or(serde_json::Value::Null);

    // 对话原文（含盆栽的话与时间戳），provider 返回为时间正序。总结请求
    // 本身不算素材；80 字截断 = 模型实际看到的上限。
    let dialogue: Vec<(String, String, String)> = parsed
        .get("lines")
        .and_then(|v| v.as_array())
        .map(|arr| {
            arr.iter()
                .filter_map(|l| {
                    let ts = l.get("ts")?.as_str()?.to_string();
                    let who = l.get("who")?.as_str()?.to_string();
                    let text = l.get("text")?.as_str()?;
                    if intent(text).is_some() {
                        return None;
                    }
                    Some((ts, who, clip(text, 80)))
                })
                .collect()
        })
        .unwrap_or_default();

    // turns 只喂计数（fallback 的「聊了 N 轮」）：用户话，去连续重复。
    // provider 封顶 60 行，天然 ≤ turn_scan，不再单独截断。
    let mut turns: Vec<String> = dialogue
        .iter()
        .filter(|(_, who, _)| who == "用户")
        .map(|(_, _, text)| clip(text, 60))
        .collect();
    turns.dedup();

    apps.sort_by(|a, b| b.1.cmp(&a.1).then(a.0.cmp(&b.0)));
    apps.truncate(3);

    // 新记忆同样取自工具返回（单一来源）；importance 排序让位给形状统一。
    let mut facts: Vec<String> = parsed
        .get("facts")
        .and_then(|v| v.as_array())
        .map(|arr| {
            arr.iter()
                .filter_map(|f| f.as_str().map(|s| clip(s, 60)))
                .collect()
        })
        .unwrap_or_default();
    facts.truncate(kind.fact_sample().max(10));

    let stats = db::window_stats(conn, &w.start_iso, &w.end_iso, &w.start_day(), &w.end_day())
        .unwrap_or_default();

    Digest {
        kind,
        window: w,
        turns,
        dialogue,
        facts,
        recall_full: out.full,
        perceived,
        clipboards,
        downloads,
        apps,
        stats,
    }
}
