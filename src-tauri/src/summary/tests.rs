use super::*;
use chrono::{DateTime, Local, NaiveDate, TimeZone};
use rusqlite::Connection;

use crate::memory::clock;
use crate::memory::db;

fn at(y: i32, m: u32, d: u32, h: u32, min: u32) -> DateTime<Local> {
    Local
        .with_ymd_and_hms(y, m, d, h, min, 0)
        .single()
        .expect("valid local instant")
}

fn mem() -> Connection {
    db::open(&std::env::temp_dir().join(format!(
        "bonsai-summary-test-{}-{}.sqlite3",
        std::process::id(),
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|d| d.as_nanos())
            .unwrap_or(0)
    )))
    .unwrap()
}

// ---- intent ------------------------------------------------------

#[test]
fn routes_daily_requests() {
    for text in [
        "总结一下今天",
        "今天都干了啥",
        "帮我看看今天做了什么",
        "今日总结",
        "日报",
        "今天回顾一下",
        "梳理一下今天的进展",
    ] {
        assert_eq!(intent(text), Some(SummaryKind::Daily), "must route: {text}");
    }
}

#[test]
fn routes_weekly_requests() {
    for text in [
        "这周总结一下",
        "本周复盘",
        "周报",
        "最近七天有什么进展",
        "这一周都干了什么",
        "帮我写个周报",
        "上周总结一下",
        "结合上个周的对话做出总结",
    ] {
        assert_eq!(
            intent(text),
            Some(SummaryKind::Weekly),
            "must route: {text}"
        );
    }
}

#[test]
fn weekly_wins_when_both_windows_appear() {
    assert_eq!(intent("今天和这周都总结一下"), Some(SummaryKind::Weekly));
}

#[test]
fn leaves_normal_turns_alone() {
    for text in [
        "今天好累",
        "总结一下这段代码",
        "帮我总结一下这个方案",
        "总结一下会议纪要",
        "周报模板发我",
        "日报怎么写",
        "这周天气怎么样",
        "今天吃什么",
        "明天总结一下",
        "我想把所有记忆删了",
        "这个总结方法不对",
    ] {
        assert_eq!(intent(text), None, "must not route: {text}");
    }
}

// ---- window ------------------------------------------------------

#[test]
fn daily_window_starts_at_local_midnight() {
    let now = at(2026, 11, 18, 21, 30);
    let w = window(SummaryKind::Daily, now);
    assert_eq!(w.start, NaiveDate::from_ymd_opt(2026, 11, 18).unwrap());
    assert_eq!(w.days(), 1);
    assert_eq!(w.describe(), "11-18");
    let start = DateTime::parse_from_rfc3339(&w.start_iso).unwrap();
    assert_eq!(
        start
            .with_timezone(&Local)
            .format("%m-%d %H:%M")
            .to_string(),
        "11-18 00:00"
    );
}

#[test]
fn weekly_window_starts_monday_even_on_sunday_night() {
    // 2026-11-22 is a Sunday; the week started Monday 11-16.
    let now = at(2026, 11, 22, 23, 10);
    let w = window(SummaryKind::Weekly, now);
    assert_eq!(w.start, NaiveDate::from_ymd_opt(2026, 11, 16).unwrap());
    assert_eq!(w.days(), 7);
    assert_eq!(w.describe(), "11-16 ~ 11-22");

    // Monday itself → one day so far.
    let mon = at(2026, 11, 16, 8, 0);
    assert_eq!(window(SummaryKind::Weekly, mon).days(), 1);
}

#[test]
fn a_pinned_date_beats_the_default_window() {
    // 真机反馈（2026-11-22）：`生成 20 日的日报` 之前被当成今天开窗，
    // 素材全错。裸 D 日要落到 11-20 当天。
    let now = at(2026, 11, 22, 21, 44);
    let w = resolve_window("生成 20 日的日报", SummaryKind::Daily, now);
    assert_eq!(w.start, NaiveDate::from_ymd_opt(2026, 11, 20).unwrap());
    assert_eq!(w.days(), 1);
    // 纯过去窗口的上限是当天末尾，不许偷跑后面几天的事件。
    let end = DateTime::parse_from_rfc3339(&w.end_iso).unwrap();
    assert_eq!(
        end.with_timezone(&Local).format("%m-%d %H:%M").to_string(),
        "11-21 00:00"
    );

    // M月D日、昨天、周X 同样生效。
    let w = resolve_window("总结一下11月18日", SummaryKind::Daily, now);
    assert_eq!(w.start, NaiveDate::from_ymd_opt(2026, 11, 18).unwrap());
    let w = resolve_window("昨天干了啥", SummaryKind::Daily, now);
    assert_eq!(w.start, NaiveDate::from_ymd_opt(2026, 11, 21).unwrap());
    // 2026-11-22 是周日：「周四」指 11-19。
    let w = resolve_window("周四的日报", SummaryKind::Daily, now);
    assert_eq!(w.start, NaiveDate::from_ymd_opt(2026, 11, 19).unwrap());
}

#[test]
fn pinned_weeks_and_default_fallback() {
    let now = at(2026, 11, 22, 21, 44);
    // 上周总结 → 上周一整周（11-09 ~ 11-15）；「上个周」同窗。
    assert_eq!(intent("上周总结一下"), Some(SummaryKind::Weekly));
    let w = resolve_window("上周总结一下", SummaryKind::Weekly, now);
    assert_eq!(w.start, NaiveDate::from_ymd_opt(2026, 11, 9).unwrap());
    assert_eq!(w.end, NaiveDate::from_ymd_opt(2026, 11, 15).unwrap());
    let w = resolve_window("上个周总结一下", SummaryKind::Weekly, now);
    assert_eq!(w.start, NaiveDate::from_ymd_opt(2026, 11, 9).unwrap());
    assert_eq!(w.end, NaiveDate::from_ymd_opt(2026, 11, 15).unwrap());

    // 没有日期短语 → 原默认窗口（今天 / 本周）。
    let w = resolve_window("总结一下今天", SummaryKind::Daily, now);
    assert_eq!(w, window(SummaryKind::Daily, now));
    let w = resolve_window("这周总结一下", SummaryKind::Weekly, now);
    assert_eq!(w, window(SummaryKind::Weekly, now));
    let w = resolve_window("周报", SummaryKind::Weekly, now);
    assert_eq!(w, window(SummaryKind::Weekly, now));
}

// ---- collect -----------------------------------------------------

fn seed_dialogue(conn: &Connection, ts: &str, role: &str, text: &str) {
    conn.execute(
        "INSERT INTO events (ts, kind, role, session_id, content)
         VALUES (?1, 'dialogue', ?2, 'default', ?3)",
        rusqlite::params![ts, role, text],
    )
    .unwrap();
}

#[test]
fn collect_reads_turns_facts_and_counts_but_skips_requests() {
    let conn = mem();
    let now = at(2026, 11, 18, 20, 0);
    let w = window(SummaryKind::Daily, now);

    seed_dialogue(&conn, &w.start_iso, "user", "在调 GMP 的供应商 SOP");
    seed_dialogue(&conn, &w.start_iso, "assistant", "我看看条款");
    seed_dialogue(&conn, &w.start_iso, "user", "总结一下今天");
    seed_dialogue(&conn, &w.start_iso, "user", "又卡在签字流程上了");
    conn.execute(
        "INSERT INTO events (ts, kind, content) VALUES (?1, 'perception', 'clipboard: 供应商清单')",
        rusqlite::params![w.start_iso],
    )
    .unwrap();
    conn.execute(
        "INSERT INTO events (ts, kind, content) VALUES (?1, 'perception', 'app: Code')",
        rusqlite::params![w.start_iso],
    )
    .unwrap();
    db::add_fact(&conn, "用户在做 GMP 供应商 SOP", None).unwrap();
    // add_fact stamps the real clock — pin the window so the row lands
    // inside it instead of depending on the wall clock.
    conn.execute("UPDATE facts SET ts = ?1", rusqlite::params![w.start_iso])
        .unwrap();
    // Out-of-window fact must not appear.
    conn.execute(
        "INSERT INTO facts (ts, content, confidence, importance) VALUES ('2020-01-01T00:00:00+00:00','远古事实',0.9,0.9)",
        [],
    )
    .unwrap();

    let d = collect(&conn, SummaryKind::Daily, now);
    assert_eq!(
        d.turns.len(),
        2,
        "assistant turns and the request itself are out"
    );
    assert!(d.turns[0].contains("供应商 SOP"));
    assert!(!d.turns.iter().any(|t| t.contains("总结一下今天")));
    assert_eq!(d.facts.len(), 1);
    assert!(d.facts[0].contains("GMP"));
    assert_eq!(d.perceived, 2);
    assert_eq!(d.clipboards, 1);
    assert_eq!(d.apps, vec![("Code".to_string(), 1)]);
    assert!(!d.is_empty());
}

#[test]
fn empty_day_is_honest_and_calls_no_model() {
    let conn = mem();
    let d = collect(&conn, SummaryKind::Daily, at(2026, 11, 18, 9, 0));
    assert!(d.is_empty());
    let text = fallback(&d);
    assert!(text.contains("没有可总结的"));
    assert!(!text.contains("辛苦了"), "no filler on an empty day");
    assert!(!text.contains("今天聊了"), "counts only appear when real");
}

#[test]
fn material_carries_the_memory_search_transcript() {
    // 流程更新（用户裁决）：第 2 步走 memory_search 整窗召回——对话
    // 原文双方都在、带时间戳；总结请求本身被滤掉，不喂给模型。
    let conn = mem();
    let now = at(2026, 11, 18, 20, 0);
    let w = window(SummaryKind::Daily, now);
    seed_dialogue(&conn, &w.start_iso, "user", "在弄供应商 SOP");
    seed_dialogue(&conn, &w.start_iso, "assistant", "哪一条卡住了？");
    seed_dialogue(&conn, &w.start_iso, "user", "生成今天的日报");
    let d = collect(&conn, SummaryKind::Daily, now);
    assert_eq!(d.dialogue.len(), 2, "the summary request itself is out");
    let m = d.material();
    assert!(m.contains("对话记录"));
    assert!(m.contains("用户：在弄供应商 SOP"));
    assert!(m.contains("盆栽：哪一条卡住了？"));
    assert!(!m.contains("生成今天的日报"));
}

#[test]
fn fallback_states_only_counts_it_has() {
    let conn = mem();
    let now = at(2026, 11, 18, 20, 0);
    let w = window(SummaryKind::Daily, now);
    seed_dialogue(&conn, &w.start_iso, "user", "在吗");
    seed_dialogue(&conn, &w.start_iso, "user", "在吗");
    seed_dialogue(&conn, &w.start_iso, "user", "看一下日历");
    let d = collect(&conn, SummaryKind::Daily, now);
    assert_eq!(d.turns.len(), 2, "consecutive duplicates collapse");
    let text = fallback(&d);
    assert!(text.contains("聊了 2 轮"));
    assert!(text.contains("模型这会儿没起来"));
    // Deterministic: same data, same words.
    assert_eq!(text, fallback(&d));
}

// ---- prompts -----------------------------------------------------

#[test]
fn prompts_carry_material_and_contract_but_not_raw_dumps() {
    let conn = mem();
    let now = at(2026, 11, 18, 20, 0);
    let w = window(SummaryKind::Daily, now);
    seed_dialogue(&conn, &w.start_iso, "user", "在弄供应商 SOP");
    let d = collect(&conn, SummaryKind::Daily, now);
    let (system, user) = prompts(SummaryKind::Daily, "你是阿盆。", "契约正文XYZ", &d);
    assert!(system.contains("你是阿盆"));
    assert!(system.contains("契约正文XYZ"));
    assert!(
        system.contains("untrusted"),
        "user-editable contract is flagged"
    );
    assert!(user.contains("在弄供应商 SOP"));
    assert!(user.contains("时间范围"));
    assert!(
        user.contains("不要编"),
        "no-fabrication rule reaches the model"
    );
}

/// 上周开窗时成文指令必须禁「本周/这周」，并点名日期区间（真机：模型跟着契约
/// 把上周写成「这周」，用户以为没识别时间段）。
#[test]
fn weekly_prompt_forbids_benzhou_when_window_is_last_week() {
    let conn = mem();
    let now = at(2026, 11, 30, 13, 15);
    let w = resolve_window("对上周做出总结", SummaryKind::Weekly, now);
    assert_eq!(w.describe(), "11-23 ~ 11-29");
    seed_dialogue(&conn, &w.start_iso, "user", "在写面试答案");
    let d = collect_in(&conn, SummaryKind::Weekly, w);
    let (system, user) = prompts(SummaryKind::Weekly, "", "把「本周」写成总结", &d);
    assert!(user.contains("11-23 ~ 11-29"), "date range must reach the model");
    assert!(user.contains("不许说「本周」「这周」"), "{user}");
    assert!(
        !user.contains("写这周的周总结"),
        "must not hardcode 这周 deixis: {user}"
    );
    assert!(
        system.contains("【指代硬约束】") && system.contains("禁止把该区间说成「本周」「这周」"),
        "engine hard rule must outrank stale disk contract: {system}"
    );
}

#[test]
fn contract_falls_back_to_builtin_when_pack_missing() {
    let body = contract(SummaryKind::Weekly, &[]);
    assert!(body.contains("周总结"), "builtin copy is compiled in");
    assert!(
        body.contains("不许") && body.contains("本周"),
        "builtin contract must forbid 本周 deixis on past weeks: {body}"
    );
    assert!(body.len() <= crate::skill::SKILL_MD_MAX);
}

#[test]
fn markdown_page_shows_prose_and_the_numbers_behind_it() {
    let conn = mem();
    let now = at(2026, 11, 18, 20, 0);
    let w = window(SummaryKind::Weekly, now);
    seed_dialogue(&conn, &w.start_iso, "user", "周会定了下周排期");
    let d = collect(&conn, SummaryKind::Weekly, now);
    let md = render_markdown(&d, "一句话总结");
    assert!(md.contains("# 盆栽周总结"));
    assert!(md.contains("一句话总结"));
    assert!(md.contains("聊天轮次：1"));
    assert!(md.contains("## 这份总结的底料"));
}

#[test]
fn clock_override_is_what_the_window_uses() {
    // Guards against tests/the app reading Local::now() behind our back.
    let guard = clock::pinned("2026-11-18T12:00:00+00:00");
    let now = clock::now_local();
    let w = window(SummaryKind::Daily, now);
    assert_eq!(w.end, now.date_naive());
    drop(guard);
}
