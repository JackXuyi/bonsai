use super::*;

#[test]
fn local_b2_calendar_or_mail_asks_for_cloud_without_model() {
    let s = mem();
    let c = card();
    let mut backend = MockBackend::new("邮件 1：12-09 14:30 项目进度汇报");
    let out = chat_turn(
        &s,
        &mut backend,
        &c,
        "s1",
        "今天有什么会或邮件？",
        10,
        false,
        crate::calendar::CalendarAccess::Denied,
    )
    .unwrap();
    assert_eq!(out.reply, LOCAL_CLOUD_TOOLS_HINT);
    assert!(out.reply.contains("云端"));
    assert!(!out.reply.contains("项目进度汇报"));
    assert!(out.tool.is_none());
    assert!(out.failure.is_none());
    let rows = with_conn(&s, |conn| db::tool_call_records(conn, 10).unwrap());
    assert!(
        rows.iter()
            .all(|r| r.tool != "calendar" && r.tool != "mail"),
        "诚实拦截不得代查日历或邮件: {rows:?}"
    );
}

#[test]
fn local_mail_question_asks_for_cloud() {
    let s = mem();
    let c = card();
    let out = chat_turn(
        &s,
        &mut MockBackend::new("有 5 封未读"),
        &c,
        "s1",
        "今天有什么邮件",
        10,
        false,
        crate::calendar::CalendarAccess::Denied,
    )
    .unwrap();
    assert_eq!(out.reply, LOCAL_CLOUD_TOOLS_HINT);
}

#[test]
fn local_smalltalk_still_reaches_the_model() {
    let s = mem();
    let c = card();
    let out = chat_turn(
        &s,
        &mut MockBackend::new("那就歇一会儿。"),
        &c,
        "s1",
        "我今天好累",
        10,
        false,
        crate::calendar::CalendarAccess::Denied,
    )
    .unwrap();
    assert_eq!(out.reply, "那就歇一会儿。");
    assert!(out.model_used);
}

#[test]
fn cloud_calendar_question_is_not_honesty_intercepted() {
    let s = mem();
    let c = card();
    let mut backend = cloud_backend(vec![content_reply("请开日历权限后再问我。")]);
    let mut kit = weather_kit();
    let out = chat_turn_with_kit(
        &s,
        &mut backend,
        &c,
        "s1",
        "今天有什么会",
        10,
        false,
        crate::calendar::CalendarAccess::Denied,
        &mut kit,
    )
    .unwrap();
    assert_ne!(out.reply, LOCAL_CLOUD_TOOLS_HINT);
    assert!(out.model_used);
}
