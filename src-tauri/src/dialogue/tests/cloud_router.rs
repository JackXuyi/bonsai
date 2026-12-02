//! P1 domain router tests (plan-perception-forced-edge).

use super::*;

/// 开关默认关：闲聊不额外消耗 route_domains 请求。
#[test]
fn router_off_by_default_skips_extra_round() {
    let s = mem();
    let c = card();
    let mut backend = cloud_backend(vec![content_reply("嗯，在呢。")]);
    let mut kit = weather_kit();
    let out = chat_turn_with_kit(
        &s,
        &mut backend,
        &c,
        "s-router-off",
        "你好",
        10,
        false,
        crate::calendar::CalendarAccess::Denied,
        &mut kit,
    )
    .unwrap();
    assert_eq!(out.reply, "嗯，在呢。");
    assert!(
        !kit.trace_ref().contains("cloud:router:"),
        "默认关不应出现 router trace"
    );
}

/// 开关开 + 词表未命中 + Router⊇perceive → 补挂；v3 无 might_* 则不强制执行。
#[test]
fn router_mounts_perceive_without_force_when_wordtable_misses() {
    let s = mem();
    let c = card();
    with_conn(&s, |conn| {
        db::set_setting(conn, SETTING_CLOUD_MULTI_AGENT_ROUTER, "true").unwrap();
    });
    let mut backend = cloud_backend(vec![
        tool_calls_reply(&[(
            "route_domains",
            serde_json::json!({
                "domains": ["perceive"],
                "reason": "模糊翻昨日电脑"
            }),
        )]),
        content_reply("昨天主要在写代码。"),
    ]);
    let mut kit = weather_kit();
    assert!(
        !kit.catalog_all()
            .iter()
            .any(|d| d.name == "perception_search"),
        "预置 kit 不含感知"
    );
    let out = chat_turn_with_kit(
        &s,
        &mut backend,
        &c,
        "s-router-perceive",
        "你好呀帮我看看",
        10,
        false,
        crate::calendar::CalendarAccess::Denied,
        &mut kit,
    )
    .unwrap();
    assert_eq!(out.reply, "昨天主要在写代码。");
    let trace = kit.trace_ref();
    assert!(
        trace.contains("cloud:router:perceive"),
        "trace={trace}"
    );
    assert!(
        kit.catalog_all()
            .iter()
            .any(|d| d.name == "perception_search"),
        "Router 应补挂 perception_search"
    );
    assert!(
        !trace.contains("cloud:forced-perception_search"),
        "无 might_perceive 不应强制执行: {trace}"
    );
    let audit = with_conn(&s, |conn| {
        conn.query_row(
            "SELECT COUNT(*) FROM tool_calls WHERE action = 'perception_search'",
            [],
            |r| r.get::<_, i64>(0),
        )
        .unwrap()
    });
    assert_eq!(audit, 0, "词表未命中则无 perception 审计行");
}

/// Q8：词表已命中 → 跳过 Router（不消耗 route_domains 脚本）。
#[test]
fn router_skips_when_wordtable_already_hits() {
    let s = mem();
    let c = card();
    with_conn(&s, |conn| {
        db::set_setting(conn, SETTING_CLOUD_MULTI_AGENT_ROUTER, "true").unwrap();
    });
    // 若 Router 误跑，会吃掉唯一脚本；本用例词表命中应直接进主循环。
    let mut backend = cloud_backend(vec![content_reply("昨天在用邮件。")]);
    let mut kit = weather_kit();
    kit.providers
        .push(Box::new(crate::perception_search::PerceptionSearchProvider));
    let out = chat_turn_with_kit(
        &s,
        &mut backend,
        &c,
        "s-router-skip",
        "调用 perception_search 查昨日事件",
        10,
        false,
        crate::calendar::CalendarAccess::Denied,
        &mut kit,
    )
    .unwrap();
    assert_eq!(out.reply, "昨天在用邮件。");
    assert!(
        kit.trace_ref().contains("cloud:router:skip-wordtable"),
        "应跳过 Router"
    );
}

/// Router 仅 act → 不强制 fs/calendar（无 forced 审计）。
#[test]
fn router_act_only_does_not_force_tools() {
    let s = mem();
    let c = card();
    with_conn(&s, |conn| {
        db::set_setting(conn, SETTING_CLOUD_MULTI_AGENT_ROUTER, "true").unwrap();
    });
    let mut backend = cloud_backend(vec![
        tool_calls_reply(&[(
            "route_domains",
            serde_json::json!({ "domains": ["act"] }),
        )]),
        content_reply("好的。"),
    ]);
    let mut kit = weather_kit();
    chat_turn_with_kit(
        &s,
        &mut backend,
        &c,
        "s-router-act",
        "随便聊聊",
        10,
        false,
        crate::calendar::CalendarAccess::Denied,
        &mut kit,
    )
    .unwrap();
    assert!(kit.trace_ref().contains("cloud:router:act"));
    let forced = with_conn(&s, |conn| {
        conn.query_row(
            "SELECT COUNT(*) FROM tool_calls WHERE action IN ('memory_search','perception_search')",
            [],
            |r| r.get::<_, i64>(0),
        )
        .unwrap()
    });
    assert_eq!(forced, 0, "act-only 不得 Force 检索工具");
}

#[test]
fn mount_force_domains_is_idempotent() {
    let mut kit = weather_kit();
    let once = mount_force_domains(&mut kit, &[RouteDomain::Perceive, RouteDomain::Perceive]);
    assert_eq!(once, vec!["perception_search"]);
    let twice = mount_force_domains(&mut kit, &[RouteDomain::Perceive]);
    assert!(twice.is_empty());
}
