//! 对话气泡的结构化展示块（plan-chat-structured-display v2）。
//!
//! 数据权威在工具实现：web_search 的 typed `SearchHit`、日历三只读工具的
//! typed `EventItem`。本模块只做「裁剪 + 白名单投影 → 可序列化 DTO」，不读
//! 模型正文、不重新查询工具。`DisplayBlock` 随 `DialogueOutcome.blocks`
//! 回前端，并在 `turn_trace.blocks_json` 落库以便刷新/翻页回放。

use chrono::{DateTime, Local};
use serde::{Deserialize, Serialize};

use crate::agent_tools::clip_chars;
use crate::calendar::{next_event, EventItem};
use crate::tools::ToolIntent;
use crate::webtools::SearchHit;

pub const MAX_BLOCKS: usize = 4;
pub const TITLE_MAX: usize = 120;
pub const SNIPPET_MAX: usize = 200;
pub const QUERY_MAX: usize = 80;
pub const CALENDAR_NAME_MAX: usize = 80;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum DisplayBlock {
    WebHits {
        query: String,
        hits: Vec<WebHit>,
    },
    CalendarAgenda {
        day: String,
        items: Vec<AgendaItem>,
    },
    CalendarNext {
        item: Option<AgendaItem>,
    },
    CalendarSearch {
        query: String,
        items: Vec<AgendaItem>,
    },
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct WebHit {
    pub title: String,
    pub url: String,
    pub snippet: String,
}

/// 只暴露卡片要用的字段；`external_id` / 出席名单 / 其它日历元数据不进 DTO。
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct AgendaItem {
    pub title: String,
    pub start_at: String,
    pub end_at: String,
    pub all_day: bool,
    pub calendar_name: Option<String>,
}

fn is_http_url(raw: &str) -> bool {
    url::Url::parse(raw)
        .map(|u| matches!(u.scheme(), "http" | "https") && u.host_str().is_some())
        .unwrap_or(false)
}

/// `web_search` 成功结果 → 来源卡。剥掉不安全的 URL（非 http/https / 解析
/// 失败整条丢弃），字段按上限截断；空结果不投影。
pub fn project_web_hits(query: &str, hits: &[SearchHit]) -> Option<DisplayBlock> {
    let hits: Vec<WebHit> = hits
        .iter()
        .filter_map(|h| {
            let url = h.url.trim();
            if !is_http_url(url) {
                return None;
            }
            Some(WebHit {
                title: clip_chars(h.title.trim(), TITLE_MAX),
                url: url.to_string(),
                snippet: clip_chars(h.snippet.trim(), SNIPPET_MAX),
            })
        })
        .collect();
    if hits.is_empty() {
        return None;
    }
    Some(DisplayBlock::WebHits {
        query: clip_chars(query.trim(), QUERY_MAX),
        hits,
    })
}

fn agenda_item(e: &EventItem) -> AgendaItem {
    AgendaItem {
        title: clip_chars(e.title.trim(), TITLE_MAX),
        start_at: e.start_at.clone(),
        end_at: e.end_at.clone(),
        all_day: e.all_day,
        calendar_name: e
            .calendar_name
            .as_ref()
            .map(|n| clip_chars(n.trim(), CALENDAR_NAME_MAX)),
    }
}

/// 日历只读工具（agenda / next / search）的 typed 结果 → 日程卡。
/// `NextEvent` 用和 `tools::answer` 同一套「下一场」选择（`next_event`）；
/// 没有下一场时不投影（不是 `item: null` 的空卡）。
pub fn project_calendar(
    intent: &ToolIntent,
    items: &[EventItem],
    now: DateTime<Local>,
) -> Option<DisplayBlock> {
    match intent {
        ToolIntent::AgendaToday => {
            if items.is_empty() {
                None
            } else {
                Some(DisplayBlock::CalendarAgenda {
                    day: "today".into(),
                    items: items.iter().map(agenda_item).collect(),
                })
            }
        }
        ToolIntent::AgendaTomorrow => {
            if items.is_empty() {
                None
            } else {
                Some(DisplayBlock::CalendarAgenda {
                    day: "tomorrow".into(),
                    items: items.iter().map(agenda_item).collect(),
                })
            }
        }
        ToolIntent::NextEvent => next_event(items, now)
            .map(|e| DisplayBlock::CalendarNext {
                item: Some(agenda_item(e)),
            }),
        ToolIntent::SearchEvent(q) => {
            if items.is_empty() {
                None
            } else {
                Some(DisplayBlock::CalendarSearch {
                    query: clip_chars(q.trim(), QUERY_MAX),
                    items: items.iter().map(agenda_item).collect(),
                })
            }
        }
        ToolIntent::None => None,
    }
}

/// 工具名 ↔ 块 kind 白名单：provider 给错形状也不渲染。
pub fn accepts(tool: &str, block: &DisplayBlock) -> bool {
    matches!(
        (tool, block),
        ("web_search", DisplayBlock::WebHits { .. })
            | ("calendar_agenda", DisplayBlock::CalendarAgenda { .. })
            | ("calendar_next", DisplayBlock::CalendarNext { .. })
            | ("calendar_search", DisplayBlock::CalendarSearch { .. })
    )
}

/// 按调用序累加，本轮最多 [`MAX_BLOCKS`] 块；超出的静默丢弃（不假装展示全部）。
pub fn absorb(blocks: &mut Vec<DisplayBlock>, tool: &str, new: &[DisplayBlock]) {
    for block in new {
        if blocks.len() >= MAX_BLOCKS {
            break;
        }
        if accepts(tool, block) {
            blocks.push(block.clone());
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn hit(title: &str, url: &str, snippet: &str) -> SearchHit {
        SearchHit {
            title: title.into(),
            url: url.into(),
            snippet: snippet.into(),
        }
    }

    fn event(title: &str, start: &str, end: &str, all_day: bool) -> EventItem {
        EventItem {
            external_id: "secret-external-id".into(),
            start_at: start.into(),
            end_at: end.into(),
            title: title.into(),
            calendar_name: Some("工作日历".into()),
            all_day,
            attendee_count: 7,
            declined: false,
            canceled: false,
            availability: None,
            reminded: true,
        }
    }

    fn now() -> DateTime<Local> {
        DateTime::parse_from_rfc3339("2026-12-01T08:00:00+08:00")
            .unwrap()
            .with_timezone(&Local)
    }

    #[test]
    fn web_hits_drop_bad_urls_and_clip_fields() {
        let hits = vec![
            hit("ok", "https://example.com/a", "snippet"),
            hit("js", "javascript:alert(1)", "snippet"),
            hit("file", "file:///etc/passwd", "snippet"),
            hit("broken", "not a url", "snippet"),
            hit("long", "http://example.org/b", &"字".repeat(500)),
        ];
        let block = project_web_hits("搜索 词", &hits).expect("block");
        let value = serde_json::to_value(&block).unwrap();
        assert_eq!(value["kind"], "web_hits");
        assert_eq!(value["query"], "搜索 词");
        let rendered = value["hits"].as_array().unwrap();
        assert_eq!(rendered.len(), 2);
        assert_eq!(rendered[0]["url"], "https://example.com/a");
        assert_eq!(rendered[1]["title"], "long");
        assert_eq!(
            rendered[1]["snippet"].as_str().unwrap().chars().count(),
            SNIPPET_MAX
        );
        let json = serde_json::to_string(&block).unwrap();
        assert!(!json.contains("untrusted"), "不夹带 untrusted 前缀");
        assert!(!json.contains("secret-external-id"));
    }

    #[test]
    fn empty_or_all_invalid_hits_project_nothing() {
        assert!(project_web_hits("qq", &[]).is_none());
        assert!(project_web_hits(
            "qq",
            &[hit("x", "ftp://example.com/a", "s")]
        )
        .is_none());
    }

    #[test]
    fn web_hits_query_is_clipped() {
        let block = project_web_hits(&"q".repeat(300), &[hit("t", "https://e.com", "s")])
            .expect("block");
        match block {
            DisplayBlock::WebHits { query, .. } => assert_eq!(query.chars().count(), QUERY_MAX),
            other => panic!("unexpected block {other:?}"),
        }
    }

    #[test]
    fn calendar_agenda_only_exposes_safe_fields() {
        let items = vec![event(
            "评审",
            "2026-12-01T10:00:00+08:00",
            "2026-12-01T11:00:00+08:00",
            false,
        )];
        let block = project_calendar(&ToolIntent::AgendaToday, &items, now()).expect("block");
        let json = serde_json::to_string(&block).unwrap();
        assert!(json.contains("评审"));
        assert!(!json.contains("secret-external-id"));
        assert!(!json.contains("attendee"));
        let value = serde_json::to_value(&block).unwrap();
        assert_eq!(value["kind"], "calendar_agenda");
        assert_eq!(value["day"], "today");
        assert_eq!(value["items"][0]["calendar_name"], "工作日历");
        assert_eq!(value["items"][0]["all_day"], false);
    }

    #[test]
    fn calendar_empty_projects_nothing() {
        assert!(project_calendar(&ToolIntent::AgendaToday, &[], now()).is_none());
        assert!(project_calendar(&ToolIntent::AgendaTomorrow, &[], now()).is_none());
        assert!(
            project_calendar(&ToolIntent::SearchEvent("预算".into()), &[], now()).is_none()
        );
    }

    #[test]
    fn calendar_next_picks_the_upcoming_event() {
        let items = vec![
            event(
                "已结束",
                "2026-12-01T07:00:00+08:00",
                "2026-12-01T07:30:00+08:00",
                false,
            ),
            event(
                "下一场",
                "2026-12-01T09:30:00+08:00",
                "2026-12-01T10:00:00+08:00",
                false,
            ),
            event(
                "更晚",
                "2026-12-01T11:00:00+08:00",
                "2026-12-01T12:00:00+08:00",
                false,
            ),
        ];
        let block = project_calendar(&ToolIntent::NextEvent, &items, now()).expect("block");
        let value = serde_json::to_value(&block).unwrap();
        assert_eq!(value["kind"], "calendar_next");
        assert_eq!(value["item"]["title"], "下一场");
        // 没有下一场 → 不投影。
        assert!(
            project_calendar(&ToolIntent::NextEvent, &items[..1], now()).is_none()
        );
    }

    #[test]
    fn calendar_search_keeps_query() {
        let items = vec![event(
            "预算评审",
            "2026-12-01T10:00:00+08:00",
            "2026-12-01T11:00:00+08:00",
            false,
        )];
        let block = project_calendar(&ToolIntent::SearchEvent("预算".into()), &items, now())
            .expect("block");
        let value = serde_json::to_value(&block).unwrap();
        assert_eq!(value["kind"], "calendar_search");
        assert_eq!(value["query"], "预算");
        assert_eq!(value["items"][0]["title"], "预算评审");
    }

    #[test]
    fn absorb_caps_at_four_and_enforces_tool_whitelist() {
        let block = project_calendar(
            &ToolIntent::AgendaToday,
            &[event(
                "会",
                "2026-12-01T10:00:00+08:00",
                "2026-12-01T11:00:00+08:00",
                true,
            )],
            now(),
        )
        .unwrap();
        let mut blocks = Vec::new();
        absorb(&mut blocks, "web_search", &[block.clone()]);
        assert!(blocks.is_empty(), "wrong tool must not project");
        for _ in 0..6 {
            absorb(&mut blocks, "calendar_agenda", &[block.clone()]);
        }
        assert_eq!(blocks.len(), MAX_BLOCKS);
    }

    #[test]
    fn display_block_roundtrips_through_json() {
        let block = project_calendar(
            &ToolIntent::AgendaTomorrow,
            &[event(
                "会",
                "2026-12-02T10:00:00+08:00",
                "2026-12-02T11:00:00+08:00",
                false,
            )],
            now(),
        )
        .unwrap();
        let json = serde_json::to_string(&block).unwrap();
        let back: DisplayBlock = serde_json::from_str(&json).unwrap();
        assert_eq!(back, block);
    }
}
