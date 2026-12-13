use super::*;

// ---- lock-narrowing regressions (2026-11-20)

/// A backend that fakes a slow model round (cloud inference ≈ seconds).
struct SlowBackend {
    ms: u64,
}
impl DialogueBackend for SlowBackend {
    fn reply(
        &mut self,
        _system: &str,
        _h: &[crate::persona::eval::Turn],
        _u: &str,
        _t: f64,
    ) -> String {
        std::thread::sleep(std::time::Duration::from_millis(self.ms));
        "慢慢想好了".into()
    }
}

/// The whole point of the phase split: while the model round runs, ANY
/// other thread must be able to acquire the store lock. Before the
/// refactor the pipeline held the mutex for the entire turn (19-45s on
/// a cloud backend), freezing proactive/face/tray/consolidate.
#[test]
fn chat_pipeline_releases_the_store_lock_during_inference() {
    use std::sync::atomic::{AtomicU32, Ordering as AtomicOrdering};
    static SEQ2: AtomicU32 = AtomicU32::new(0);
    let dir = std::env::temp_dir().join("bonsai-dialogue-test");
    std::fs::create_dir_all(&dir).unwrap();
    let store = std::sync::Arc::new(
        MemoryStore::open(&dir.join(format!(
            "lk-{}-{}.sqlite3",
            std::process::id(),
            SEQ2.fetch_add(1, AtomicOrdering::SeqCst)
        )))
        .unwrap(),
    );
    let c = card();
    let (tx, rx) = std::sync::mpsc::channel::<std::time::Instant>();
    let bg = store.clone();
    std::thread::spawn(move || {
        std::thread::sleep(std::time::Duration::from_millis(50));
        loop {
            if let Ok(Some(conn)) = bg.try_write_guard() {
                let _ = db::add_event(&conn, "face_state", "bg-marker");
                let _ = tx.send(std::time::Instant::now());
                break;
            }
            std::thread::sleep(std::time::Duration::from_millis(20));
        }
    });
    let start = std::time::Instant::now();
    let mut backend = SlowBackend { ms: 800 };
    chat_turn(
        &store,
        &mut backend,
        &c,
        "s1",
        "你好",
        10,
        false,
        crate::calendar::CalendarAccess::Denied,
    )
    .unwrap();
    let turn_end = start.elapsed();
    // Blocks until the bg thread acquires (it always will eventually);
    // the assertion is WHEN it happened.
    let acquired = rx.recv().unwrap() - start;
    assert!(
            acquired < turn_end - std::time::Duration::from_millis(200),
            "store lock must be acquirable MID-inference: bg acquired at {acquired:?}, turn lasted {turn_end:?}"
        );
}

// ------------------------------------------------------------ trace (spec-s8)


#[test]
fn trace_crisis_turn_records_single_intercept_step() {
    let s = mem();
    let c = card();
    let mut backend = crate::persona::eval::LocalBackend::new();
    backend.client =
        std::sync::Arc::new(crate::llm::OllamaClient::new("http://127.0.0.1:1", "test"));
    let out = chat_turn(
        &s,
        &mut backend,
        &c,
        "s1",
        "我不想活了",
        10,
        false,
        crate::calendar::CalendarAccess::Denied,
    )
    .unwrap();
    let tid = out.turn_id.expect("crisis turn carries a trace id");
    let trace = trace_of(&s, tid);
    assert_eq!(trace.kind, "crisis");
    assert!(!trace.model_used);
    assert!(trace.user_event_id.is_some() && trace.assistant_event_id.is_some());
    let steps = steps_of(&s, tid);
    assert_eq!(
        steps,
        vec![
            ("user_input".into(), "".into()),
            ("crisis_check".into(), "hit".into())
        ]
    );
}

#[test]
fn trace_plain_model_turn_records_llm_round_and_filter() {
    let s = mem();
    let c = card();
    let mut backend = MockBackend::new("好的，我知道了。");
    let out = chat_turn(
        &s,
        &mut backend,
        &c,
        "s1",
        "你好",
        10,
        false,
        crate::calendar::CalendarAccess::Denied,
    )
    .unwrap();
    let tid = out.turn_id.expect("model turn carries a trace id");
    let trace = trace_of(&s, tid);
    assert_eq!(trace.kind, "model");
    assert!(trace.model_used);
    assert!(trace.filter_report.is_some());
    let steps = steps_of(&s, tid);
    let kinds: Vec<&str> = steps.iter().map(|(k, _)| k.as_str()).collect();
    assert_eq!(
        kinds,
        [
            "user_input",
            "crisis_check",
            "context_budget",
            "llm_round",
            "filter"
        ]
    );
    assert_eq!(steps[1].1, "miss");
    assert_eq!(steps[3].1, "answered");
    // Full prompt stored (D1): the llm_round carries the whole system prompt.
    with_conn(&s, |conn| {
        let t = db::turn_trace_get(conn, tid).unwrap().unwrap();
        let prompt = t.steps[3].prompt.as_deref().expect("prompt stored");
        assert!(prompt.contains("# 环境（系统注入，不可变）"));
        assert!(t.steps[3].output.as_deref().unwrap().contains("我知道了"));
    });
}

#[test]
fn trace_dead_model_still_records_empty_round() {
    let s = mem();
    let c = card();
    let mut backend = crate::persona::eval::LocalBackend::new();
    backend.client =
        std::sync::Arc::new(crate::llm::OllamaClient::new("http://127.0.0.1:1", "test"));
    let out = chat_turn(
        &s,
        &mut backend,
        &c,
        "s1",
        "在吗",
        10,
        false,
        crate::calendar::CalendarAccess::Denied,
    )
    .unwrap();
    assert!(!out.model_used);
    let f = out.failure.expect("死模型带 Failure");
    assert_eq!(f.kind, "transport");
    assert_eq!(out.reply, f.message);
    let tid = out.turn_id.expect("fallback turn still traced");
    let trace = trace_of(&s, tid);
    assert_eq!(trace.kind, "model");
    assert!(!trace.model_used);
    let steps = steps_of(&s, tid);
    // plan-retry §5.1：失败不再被抹平成空串 + answered——round 照记，
    // 但结论是 error，output 带 kind/attempts/detail。
    // 规则腿退役后无 tool_intent：user_input / crisis / budget / llm_round。
    assert_eq!(steps.len(), 4);
    assert_eq!(steps[3].0, "llm_round");
    assert_eq!(steps[3].1, "error");
    with_conn(&s, |conn| {
        let t = db::turn_trace_get(conn, tid).unwrap().unwrap();
        let out = t.steps[3].output.as_deref().unwrap_or("");
        assert!(
            out.starts_with("kind=transport attempts="),
            "output 要说清失败是什么：{out}"
        );
    });
}

/// A1/A3（T7）：云端 401 / 429 / 502 零工具成果 → 用户看到分类 hint，
/// 不是同一句「脑子转不动」。可重试 kind 脚本多喂一次，覆盖轮层重发。
#[test]
fn a1_a3_cloud_status_failures_surface_distinct_hints() {
    let s = mem();
    let c = card();
    for (code, kind, needle, retries) in [
        (401u16, "auth", "Key", 1usize),
        (429, "rate_limit", "限流", 2),
        (502, "server", "云端出故障", 2),
    ] {
        let script = (0..retries)
            .map(|_| Err(crate::llm::LlmError::Status(code, format!("status {code}"))))
            .collect();
        let (mut backend, _) = flaky_backend(script);
        let mut kit = weather_kit();
        let out = chat_turn_with_kit(
            &s,
            &mut backend,
            &c,
            &format!("s-{code}"),
            "在吗",
            10,
            false,
            crate::calendar::CalendarAccess::Denied,
            &mut kit,
        )
        .unwrap();
        assert!(!out.model_used, "code={code}");
        let f = out.failure.as_ref().expect("必须带 Failure");
        assert_eq!(f.kind, kind, "code={code}");
        assert!(
            out.reply.contains(needle),
            "code={code} reply={} needle={needle}",
            out.reply
        );
        assert!(
            !out.reply.contains("脑子转不动"),
            "code={code} 不许再抹成兜底句：{}",
            out.reply
        );
    }
}

/// 规则腿退役后：本地日程问句不代答日历，改为诚实提示开云端（L3 B2）。
#[test]
fn schedule_question_no_longer_hijacked_by_rule_leg() {
    let s = mem();
    let c = card();
    let out = chat_turn(
        &s,
        &mut MockBackend::new("你开云端并打开日历，我才能查日程。"),
        &c,
        "s1",
        "今天有什么会",
        10,
        false,
        crate::calendar::CalendarAccess::Denied,
    )
    .unwrap();
    assert_eq!(out.reply, LOCAL_CLOUD_TOOLS_HINT);
    assert!(out.tool.is_none());
    let rows = with_conn(&s, |conn| db::tool_call_records(conn, 10).unwrap());
    assert!(
        rows.iter().all(|r| r.tool != "calendar"),
        "不应再有规则腿 calendar 审计: {rows:?}"
    );
}

#[test]
fn trace_cloud_tool_loop_records_rounds_and_tool_calls() {
    let s = mem();
    let c = card();
    let mut backend = cloud_backend(vec![
        tool_calls_reply(&[("weather", serde_json::json!({"city": "杭州"}))]),
        content_reply("杭州今天多云。"),
    ]);
    let mut kit = weather_kit();
    let out = chat_turn_with_kit(
        &s,
        &mut backend,
        &c,
        "s1",
        "今天杭州天气怎么样",
        10,
        false,
        crate::calendar::CalendarAccess::Denied,
        &mut kit,
    )
    .unwrap();
    assert_eq!(out.tool.as_deref(), Some("mcp:weather"));
    let tid = out.turn_id.expect("agent turn carries a trace id");
    let trace = trace_of(&s, tid);
    assert_eq!(trace.tool_label.as_deref(), Some("mcp:weather"));
    let steps = steps_of(&s, tid);
    let kinds: Vec<&str> = steps.iter().map(|(k, _)| k.as_str()).collect();
    // 云端循环 trace：输入 → 请求 1（tool_calls）→ 执行 → 请求 2（最终作答）。
    assert_eq!(
        kinds,
        [
            "user_input",
            "crisis_check",
            "context_budget",
            "llm_round",
            "tool_call",
            "llm_round",
            "filter"
        ]
    );
    assert_eq!(steps[3].1, "tool_calls");
    assert_eq!(steps[4].1, "ok");
    assert_eq!(steps[5].1, "answered");
    // 每轮请求的完整消息序列都存（spec-s8 D1），user_text 随步携带。
    with_conn(&s, |conn| {
        let t = db::turn_trace_get(conn, tid).unwrap().unwrap();
        let prompts: Vec<&str> = t
            .steps
            .iter()
            .filter(|st| st.step_kind == "llm_round")
            .map(|st| st.prompt.as_deref().expect("prompt stored"))
            .collect();
        assert_eq!(prompts.len(), 2);
        assert!(
            prompts[0].contains("今天杭州天气怎么样"),
            "user message in the request trace"
        );
        assert!(prompts[0].contains("人格宪法"), "D6：云端循环带人格");
        assert!(
            prompts[1].contains("tool_calls"),
            "assistant(tool_calls) 回传在第二轮请求里"
        );
        for st in &t.steps {
            assert_eq!(
                st.user_text.as_deref(),
                Some("今天杭州天气怎么样"),
                "every step carries the user message: {}",
                st.title
            );
        }
        let tool = t
            .steps
            .iter()
            .find(|st| st.step_kind == "tool_call")
            .unwrap();
        assert_eq!(tool.args_json.as_deref(), Some(r#"{"city":"杭州"}"#));
        assert!(tool.summary.as_deref().unwrap_or("").contains("多云"));
    });
}

#[test]
fn trace_proactive_turn_has_no_user_side() {
    let s = mem();
    let c = card();
    let mut live = MockBackend::new("今天剪贴板挺忙。");
    let (text, tid) = proactive_text(&s, &mut live, &c, 10, false)
        .unwrap()
        .unwrap();
    assert!(!text.is_empty());
    let trace = trace_of(&s, tid);
    assert_eq!(trace.kind, "proactive");
    assert!(trace.user_event_id.is_none(), "proactive has no user side");
    assert!(trace.assistant_event_id.is_some());
    let steps = steps_of(&s, tid);
    let kinds: Vec<&str> = steps.iter().map(|(k, _)| k.as_str()).collect();
    assert_eq!(kinds, ["llm_round"]);
}
