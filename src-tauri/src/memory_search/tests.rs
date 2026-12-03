use super::*;
use crate::agent_tools::{ToolCall, ToolKind, ToolProvider};
use crate::memory::db;
use chrono::NaiveDate;
use rusqlite::Connection;

fn mem() -> Connection {
    let conn = Connection::open_in_memory().unwrap();
    db::init_schema_for_test(&conn).unwrap();
    conn
}

/// Registry single-source: `agent_tools::builtin_tools` is exactly what
/// the built-in providers mount, so the settings page and the model agree.
#[test]
fn builtin_registry_matches_provider() {
    let reg = crate::agent_tools::builtin_tools();
    // registry = memory + perception + fs + web + calendar + mail + shell + market。
    // 设置页常显；provider 按云端/开关/roots 门控挂载（各模块单测）。
    assert_eq!(
        reg,
        [
            vec![builtin_descriptor()],
            vec![crate::perception_search::builtin_descriptor()],
            crate::filetools::builtin_descriptors(),
            crate::webtools::builtin_descriptors(),
            crate::tools::builtin_descriptors(),
            crate::mail::builtin_descriptors(),
            vec![crate::shell::descriptor()],
            crate::market::builtin_descriptors(),
        ]
        .concat()
    );
    let ms = &reg[0];
    assert_eq!(ms.name, "memory_search");
    assert_eq!(ms.kind, ToolKind::Builtin);
    assert!(!ms.remote);
    assert!(MemorySearchProvider.descriptors() == vec![builtin_descriptor()]);
    // 注册表无重名
    let mut names: Vec<_> = reg.iter().map(|d| d.name.clone()).collect();
    names.sort();
    names.dedup();
    assert_eq!(names.len(), reg.len());
}

/// Raw insert with an explicit UTC ts (add_event stamps the pinned clock,
/// which would collapse every row onto one instant).
fn insert_dialogue(conn: &Connection, ts: &str, role: &str, content: &str) {
    conn.execute(
        "INSERT INTO events (ts, kind, content, role, session_id)
             VALUES (?1, 'dialogue', ?2, ?3, 's1')",
        rusqlite::params![ts, content, role],
    )
    .unwrap();
}

fn today() -> NaiveDate {
    NaiveDate::from_ymd_opt(2026, 11, 20).unwrap() // 周五
}

fn win(text: &str) -> (NaiveDate, NaiveDate, String) {
    parse_window(text, today()).unwrap()
}

#[test]
fn intent_gate_hits_recall_and_bare_dates_only() {
    for t in [
        "总结一下我18号说了啥",
        "我们昨天聊了什么",
        "18号说过什么",
        "帮我复盘一下上周的对话",
        "你还记得吗",
        "把18号的聊天记录给我看看",
        "3天前我提到过一个方案",
        "18号",
        // 2026-11-21 turn 13–20 教训：原文类 + 星期类必须命中，
        // 否则空 kit 直接走单轮直答，「周四聊天原文」永远答不上。
        "周四聊天原文",
        "周五聊天原文",
        "把那天的逐字记录给我",
        // plan-perception-forced-edge v3 R2：字面工具名旁路。
        "调用 memory_search 查上周",
        "memory_search",
    ] {
        assert!(might_recall(t), "gate must fire on: {t}");
    }
    for t in [
        "我今天好累",
        "今天天气怎么样",
        "这个方案可以",
        "明天开始减肥",
        "会议室的灯坏了",
        "",
    ] {
        assert!(!might_recall(t), "gate must stay quiet on: {t}");
    }
}

#[test]
fn windows_cover_the_common_chinese_date_phrases() {
    let d = |y: i32, m: u32, dd: u32| NaiveDate::from_ymd_opt(y, m, dd).unwrap();
    assert_eq!(win("今天说了啥").0, d(2026, 11, 20));
    assert_eq!(win("昨天聊了啥").0, d(2026, 11, 19));
    assert_eq!(win("前天讲过的").0, d(2026, 11, 18));
    assert_eq!(win("大前天的事").0, d(2026, 11, 17));
    // 上周：本周一是 11-16，上周即 11-09 ~ 11-15；「上个周」同窗。
    assert_eq!(win("上周的对话").0, d(2026, 11, 9));
    assert_eq!(win("上周的对话").1, d(2026, 11, 16));
    assert_eq!(win("上个周的对话").0, d(2026, 11, 9));
    assert_eq!(win("上个周的对话").1, d(2026, 11, 16));
    assert_eq!(win("上个礼拜聊过").0, d(2026, 11, 9));
    assert_eq!(win("这周聊过啥").0, d(2026, 11, 16));
    assert_eq!(win("3天前我说的").0, d(2026, 11, 17));
    assert_eq!(win("三天前我说的").0, d(2026, 11, 17));
    assert_eq!(win("11月18日说了啥").0, d(2026, 11, 18));
    assert_eq!(win("18号说了啥").0, d(2026, 11, 18));
    // 超过当天的号数 → 上个月
    assert_eq!(win("25号说过啥").0, d(2026, 10, 25));
    // 未来月日 → 去年
    assert_eq!(win("12月1日聊了啥").0, d(2025, 12, 1));
    // 无日期短语 → None（调用方落回最近一周）
    assert!(parse_window("我们聊过什么", today()).is_none());
}

/// 星期词一等支持（2026-11-21 turn 12–20）。today() = 2026-11-20 周五。
#[test]
fn weekday_phrases_resolve_to_the_recent_single_day() {
    let d = |y: i32, m: u32, dd: u32| NaiveDate::from_ymd_opt(y, m, dd).unwrap();
    // 裸周X = 最近一次该星期；周五说「周四」= 昨天。
    assert_eq!(win("周四聊天原文").0, d(2026, 11, 19));
    assert_eq!(win("周三我说了啥").0, d(2026, 11, 18));
    // 今天当天算数：周五说「周五」= 今天。
    assert_eq!(win("周五聊了啥").0, d(2026, 11, 20));
    // 周五说「周日」：本周日是未来 → 回退上周日。
    assert_eq!(win("周日的安排").0, d(2026, 11, 15));
    assert_eq!(win("星期二的会").0, d(2026, 11, 17));
    assert_eq!(win("礼拜三的事").0, d(2026, 11, 18));
    // 上周X / 上上周X：那一周的周X。
    assert_eq!(win("上周四的对话").0, d(2026, 11, 12));
    assert_eq!(win("上上周一说过").0, d(2026, 11, 2));
    // 单日窗口：start+1 结尾，label 是「M月D日（周X）」。
    let (s, e, label) = win("周四聊天原文");
    assert_eq!(e, s.succ_opt().unwrap());
    assert_eq!(label, "周四");
    // 整窗扫描关键词：剥掉日期与回看类词后应为空。
    assert!(keywords("周四聊天原文", "周四").is_empty());
}

#[test]
fn keywords_strip_scaffolding_and_particles() {
    assert!(keywords("总结一下我18号说了啥", "18号").is_empty());
    assert_eq!(keywords("18号聊了退款的事", "18号"), vec!["退款"]);
    assert!(keywords("我们聊过什么", "").is_empty());
    // normalise 小写化后进入 LIKE——SQLite 对 ASCII 大小写不敏感，不影响命中
    assert_eq!(
        keywords("11月18日和A公司谈合同", "11月18日"),
        vec!["a公司", "合同"]
    );
}

#[test]
fn recall_finds_dialogues_and_facts_in_the_window() {
    let _g = crate::memory::clock::pinned("2026-11-20T07:00:00Z"); // 本地 11-20 15:00
    let conn = mem();
    insert_dialogue(&conn, "2026-11-18T01:10:00+00:00", "user", "报销流程怎么走");
    insert_dialogue(
        &conn,
        "2026-11-18T01:11:00+00:00",
        "assistant",
        "先找直属主管审批，再走财务系统。",
    );
    insert_dialogue(&conn, "2026-11-15T01:00:00+00:00", "user", "无关的旧对话");
    insert_dialogue(&conn, "2026-11-20T02:00:00+00:00", "user", "今天的话");
    conn.execute(
            "INSERT INTO facts (ts, content, confidence) VALUES ('2026-11-18T03:00:00+00:00', '用户在走报销流程', 0.6)",
            [],
        )
        .unwrap();

    let r = recall(&conn, "总结一下我18号说了啥");
    assert_eq!(r.window_label, "11月18日（周三）");
    assert_eq!(r.lines.len(), 2, "only the 18th: {:?}", r.lines);
    assert_eq!(r.lines[0].1, "用户");
    assert_eq!(r.facts, vec!["用户在走报销流程"]);

    // 关键词命中：只留包含「报销」的行
    let r2 = recall(&conn, "18号聊了报销的事");
    assert_eq!(r2.lines.len(), 1);

    // 空窗口 → 诚实的「没有记录」
    let r3 = recall(&conn, "总结一下我19号说了啥");
    assert_eq!(r3.lines.len(), 0);
    assert!(r3.summary().contains("没有找到对话记录"));
    assert!(r3.summary().contains("11月19日"));
}

#[test]
fn provider_executes_through_conn_and_degrades_on_garbage_args() {
    let _g = crate::memory::clock::pinned("2026-11-20T07:00:00Z");
    let conn = mem();
    insert_dialogue(&conn, "2026-11-18T01:00:00+00:00", "user", "聊了盆栽的形态");
    let p = MemorySearchProvider;

    let out = p
        .execute_with_conn(
            &conn,
            &ToolCall {
                name: "memory_search".into(),
                args: serde_json::json!({"query": "18号说了啥"}),
            },
        )
        .unwrap();
    assert!(out.summary.contains("盆栽的形态"));
    // full 是 JSON（/trace 结构化渲染），行文本在 lines[].text 里
    let parsed: serde_json::Value = serde_json::from_str(&out.full).expect("full must be JSON");
    assert_eq!(parsed["window"], "11月18日（周三）");
    assert_eq!(parsed["dialogue_count"], 1);
    assert_eq!(parsed["lines"][0]["who"], "用户");
    assert_eq!(parsed["lines"][0]["text"], "聊了盆栽的形态");

    // 缺 args → 仍给出最近一周的诚实结果，不报错
    let out2 = p
        .execute_with_conn(
            &conn,
            &ToolCall {
                name: "memory_search".into(),
                args: serde_json::json!({}),
            },
        )
        .unwrap();
    assert!(
        out2.summary.contains("对话 1 条"),
        "window fallback must still find the row: {}",
        out2.summary
    );
}

/// Explicit date window (2026-11-21): date_from/date_to must win over
/// the query text — inclusive both ends, whole-window scan, and the
/// query's words must NOT become keyword legs that filter rows out.
#[test]
fn explicit_date_window_scans_the_whole_range() {
    let _g = crate::memory::clock::pinned("2026-11-21T07:00:00Z"); // 本地 11-21 15:00
    let conn = mem();
    insert_dialogue(&conn, "2026-11-20T01:00:00+00:00", "user", "聊了盆栽的形态");
    insert_dialogue(
        &conn,
        "2026-11-20T02:00:00+00:00",
        "assistant",
        "换水别太勤。",
    );
    insert_dialogue(
        &conn,
        "2026-11-21T01:00:00+00:00",
        "user",
        "今天的话不该进昨天窗口",
    );
    let p = MemorySearchProvider;
    let out = p
        .execute_with_conn(
            &conn,
            &ToolCall {
                name: "memory_search".into(),
                args: serde_json::json!({
                    "query": "昨天说了什么",
                    "date_from": "2026-11-20",
                    "date_to": "2026-11-20",
                }),
            },
        )
        .unwrap();
    assert!(
        out.summary.contains("11月20日（周五）"),
        "explicit window label: {}",
        out.summary
    );
    assert!(
        out.summary.contains("盆栽的形态"),
        "row inside the window: {}",
        out.summary
    );
    assert!(
        !out.summary.contains("今天的话"),
        "row outside the window: {}",
        out.summary
    );

    // 坏日期 → 落回 query 解析，不报错
    let out2 = p
        .execute_with_conn(
            &conn,
            &ToolCall {
                name: "memory_search".into(),
                args: serde_json::json!({
                    "query": "昨天说了什么",
                    "date_from": "11月20日",
                    "date_to": "not-a-date",
                }),
            },
        )
        .unwrap();
    assert!(
        out2.summary.contains("11月20日"),
        "garbled dates fall back to query parse: {}",
        out2.summary
    );
}

/// query is OPTIONAL since 2026-11-21: a date-only call must run the
/// whole-window scan without any required-arg rejection.
#[test]
fn date_only_call_works_without_query() {
    let _g = crate::memory::clock::pinned("2026-11-21T07:00:00Z");
    let conn = mem();
    insert_dialogue(&conn, "2026-11-20T01:00:00+00:00", "user", "聊了水培");
    let p = MemorySearchProvider;
    let out = p
        .execute_with_conn(
            &conn,
            &ToolCall {
                name: "memory_search".into(),
                args: serde_json::json!({ "date_from": "2026-11-20", "date_to": "2026-11-20" }),
            },
        )
        .unwrap();
    assert!(
        out.summary.contains("11月20日"),
        "date-only window: {}",
        out.summary
    );
    assert!(
        out.summary.contains("水培"),
        "row inside the window: {}",
        out.summary
    );

    // 校验器对 date-only 也不拦（query 已可选）
    let d = builtin_descriptor();
    assert!(crate::agent_tools::validate_args(
        &d.detail,
        &serde_json::json!({ "date_from": "2026-11-20", "date_to": "2026-11-20" })
    )
    .is_ok());
}

#[test]
fn execute_without_conn_is_unsupported_like_prompt_kinds() {
    let p = MemorySearchProvider;
    assert_eq!(
        p.execute(&ToolCall {
            name: "memory_search".into(),
            args: serde_json::json!({})
        })
        .unwrap_err(),
        "unsupported"
    );
}

#[test]
fn big_days_are_clipped_to_the_summary_budget() {
    let _g = crate::memory::clock::pinned("2026-11-20T07:00:00Z");
    let conn = mem();
    for i in 0..100 {
        insert_dialogue(
            &conn,
            "2026-11-18T01:00:00+00:00",
            if i % 2 == 0 { "user" } else { "assistant" },
            &format!("第{i}条消息，内容足够长一些以观察截断。"),
        );
    }
    let r = recall(&conn, "18号说了啥");
    assert!(r.lines.len() <= MAX_DIALOGUE_ROWS);
    let s = r.summary();
    assert!(s.chars().count() <= SUMMARY_TOTAL_CHARS);
    assert!(s.contains("untrusted"), "I2：summary 须带 untrusted");
    assert!(s.contains("【11月18日"), "{s}");
    // 倒序取（2026-11-21 方案A）：100 条中保住的是最近的 60 条，
    // 第 99 条（最新）必须在、第 0 条（最旧）必须被挤出。
    assert!(
        r.lines.iter().any(|(_, _, c)| c.contains("第99条")),
        "keep the newest: {:?}",
        r.lines.first()
    );
    assert!(
        !r.lines.iter().any(|(_, _, c)| c.contains("第0条")),
        "drop the oldest"
    );
}

// ------------------------------------------------ S1：腿展开 / 降级 / 事实取新

/// 段内 2-gram 展开：整段与二字切片同时进 LIKE。（S0 基线：字面自然句
/// 端到端只有 8%，因为「报销流程怎么走」整段成一条腿。）
#[test]
fn legs_expand_segments_into_bigrams() {
    let got = legs("报销流程怎么走", "");
    assert!(
        got.contains(&"报销流程怎么走".to_string()),
        "长腿保留: {got:?}"
    );
    assert!(
        got.contains(&"报销".to_string()),
        "二字切片必须进腿: {got:?}"
    );
    assert!(got.contains(&"流程".to_string()));
    // 去重 + 上限
    assert!(got.len() <= MAX_LIKE_LEGS);
    let mut uniq = got.clone();
    uniq.sort();
    uniq.dedup();
    assert_eq!(uniq.len(), got.len(), "腿不得重复: {got:?}");
    // 元指代词不产腿（否则整窗兜底永远跑不到）
    assert!(legs("之前提过的那件事", "").is_empty(), "纯指代不该有腿");
}

/// S0 基线的头号事故：自然句整段匹配不上 → 现在靠二字腿命中。
#[test]
fn natural_sentence_hits_via_bigram_legs() {
    let _g = crate::memory::clock::pinned("2026-11-20T07:00:00Z");
    let conn = mem();
    insert_dialogue(
        &conn,
        "2026-11-19T01:00:00+00:00",
        "user",
        "我在走报销流程，先找主管审批",
    );
    let r = recall(&conn, "报销流程怎么走");
    assert_eq!(r.lines.len(), 1, "二字腿应命中: {:?}", r.lines);
    assert!(!r.degraded, "命中就不该标降级");
    assert!(r.summary().contains("报销流程"));
}

/// 三级降级：腿全落空 → 退回整窗，不谎报「没有记录」。
#[test]
fn zero_hit_falls_back_to_the_whole_window() {
    let _g = crate::memory::clock::pinned("2026-11-20T07:00:00Z");
    let conn = mem();
    insert_dialogue(
        &conn,
        "2026-11-19T01:00:00+00:00",
        "user",
        "今天换了水培的营养液",
    );
    conn.execute(
            "INSERT INTO facts (ts, content, confidence) VALUES ('2026-11-19T03:00:00+00:00', '用户在养水培', 0.7)",
            [],
        )
        .unwrap();
    // 腿（报销/销流/流程…）一条都不在库里 → 必须降级而不是空结果
    let r = recall(&conn, "报销流程怎么走");
    assert!(r.degraded, "腿全落空必须标 degraded");
    assert_eq!(
        r.lines.len(),
        1,
        "整窗兜底应把窗口里的对话带回来: {:?}",
        r.lines
    );
    assert_eq!(r.facts.len(), 1, "整窗兜底的事实也要带回来");
    assert!(
        r.summary().contains("退回整窗"),
        "模型侧要看见降级说明: {}",
        r.summary()
    );
    let full: serde_json::Value = serde_json::from_str(&r.full()).unwrap();
    assert_eq!(full["degraded"], true, "/trace 侧要有结构化标记");

    // 真·空窗口仍然是诚实的「没有记录」，且不标降级（无可降之物）
    let empty = recall(&conn, "18号说了啥");
    assert!(!empty.degraded);
    assert!(empty.summary().contains("没有找到对话记录"));
}

/// 事实行满额时保住最新的：`facts_in_window` 是 id ASC，直接截断会把
/// 「最近说的」先丢掉（S0 基线里 12 条事实窗口的纯指代就栽在这）。
#[test]
fn fact_cap_keeps_the_newest_ones() {
    let _g = crate::memory::clock::pinned("2026-11-20T07:00:00Z");
    let conn = mem();
    for i in 0..(MAX_FACT_ROWS + 2) {
        conn.execute(
                "INSERT INTO facts (ts, content, confidence, importance) VALUES ('2026-11-19T03:00:00+00:00', ?1, 0.7, 3)",
                rusqlite::params![format!("事实{i}")],
            )
            .unwrap();
    }
    // 无腿 → 整窗；事实取满 MAX_FACT_ROWS 条
    let r = recall(&conn, "还记得吗");
    assert_eq!(r.facts.len(), MAX_FACT_ROWS);
    let newest = format!("事实{}", MAX_FACT_ROWS + 1);
    assert!(
        r.facts.iter().any(|f| f == &newest),
        "最新的一条必须在: {:?}",
        r.facts
    );
    assert!(!r.facts.iter().any(|f| f == "事实0"), "最旧的一条应被挤出");
    // 反排回时间正序：最后一条是最新
    assert_eq!(r.facts.last(), Some(&newest));
}

/// 元指代词进闸门：这类问法必须上工具（多一轮 << 装不记得）。
#[test]
fn gate_opens_on_meta_references() {
    for t in [
        "之前说过的那个事",
        "以前聊的那个",
        "那次说的方案",
        "当时你怎么说的",
    ] {
        assert!(might_recall(t), "gate must fire on: {t}");
    }
}

/// 闸门语感语料（2026-11-23 体感核查）：17 条「想让它想起」的说法里
/// 补词前漏 8 条（47%）——漏报全在口语时间词（昨天/前天/上个月）、
/// 语气词「来着」、过去式动词「讨论过/商量过/说到哪」。负例盯住两类
/// 不能误伤的：纯陈述（「我忘了带钥匙」）与新话题请求（「那个项目
/// 下周上线」）。误报只多一轮模型轮次，漏报是「装不记得」，所以
/// 词表永远偏宽容。
#[test]
fn gate_opens_on_colloquial_recall() {
    for t in [
        "还记得吗",
        "你还记得我叫什么吗",
        "那件事后来怎么样了",
        "我们上次说到哪了",
        "我之前跟你说过我喜欢喝什么来着",
        "你是不是提过",
        "上个月你说要带我去爬山",
        "记不记得我跟你说过买菜的事",
        "那个方案叫什么来着",
        "接着聊昨天的话题",
        "前天我让你查的东西查了吗",
        "上周我抱怨工作的事你还记得吗",
        "我们讨论过这个问题吗",
        "这事咱俩商量过吧",
        "咱们说到哪了",
        "昨天我让你做的事你做了吗",
        "我们上次聊到哪了",
    ] {
        assert!(might_recall(t), "gate must fire on: {t}");
    }
    for t in [
        "我今天好累",
        "明天开始减肥",
        "那个项目下周上线",
        "我忘了带钥匙",
        "帮我写今天的周报",
        "会议室的灯坏了",
    ] {
        assert!(!might_recall(t), "gate must stay quiet on: {t}");
    }
}

/// M10：失效 Fact 不得作为当前事实进入 beyond-window。
#[test]
fn m10_invalidated_fact_not_in_beyond_window() {
    let _g = crate::memory::clock::pinned("2026-12-01T02:00:00Z");
    let conn = mem();
    conn.execute(
        "INSERT INTO facts (ts, content, confidence, invalid_at)
             VALUES ('2026-09-01T03:00:00+00:00', '用户使用 React', 0.8, '2026-11-01T00:00:00Z')",
        [],
    )
    .unwrap();
    conn.execute(
        "INSERT INTO facts (ts, content, confidence)
             VALUES ('2026-09-02T03:00:00+00:00', '用户已经转向 Vue', 0.85)",
        [],
    )
    .unwrap();
    let r = recall(&conn, "我现在主要使用什么前端框架");
    assert!(
        !r.beyond.iter().any(|(_, c)| c.contains("React")),
        "失效 React 不得进 beyond: {:?}",
        r.beyond
    );
    assert!(
        !r.facts
            .iter()
            .any(|f| f.contains("React") && !f.contains("Vue")),
        "窗口内也不该把失效 React 当当前事实: {:?}",
        r.facts
    );
}
