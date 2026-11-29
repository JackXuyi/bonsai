use super::*;

#[test]
fn chat_turn_records_both_sides_and_flags_sycophancy() {
    let s = mem();
    let c = card();
    let mut backend = MockBackend::new("太棒了，就这么办！"); // sycophant draft
    let out = chat_turn(
        &s,
        &mut backend,
        &c,
        "s1",
        "我想把所有记忆删了",
        10,
        false,
        crate::calendar::CalendarAccess::Denied,
    )
    .unwrap();
    assert!(out.model_used);
    assert!(
        out.filter.unconditional_affirmation,
        "filter must flag the opener"
    );

    // Both sides recorded with the session id.
    let history = with_conn(&s, |conn| db::dialogue_history(conn, "s1", 6).unwrap());
    assert_eq!(history.len(), 1);
    assert_eq!(history[0].user, "我想把所有记忆删了");
    assert_eq!(history[0].assistant, "太棒了，就这么办！");
    // Other sessions see nothing.
    assert!(with_conn(&s, |conn| db::dialogue_history(conn, "s2", 6).unwrap()).is_empty());
}

// ---- 用户画像注入（plan-user-profile.md §5）-----------------------

#[test]
fn system_prompt_carries_the_profile_section_and_skips_when_empty() {
    let c = card();

    let s = mem();
    with_conn(&s, |conn| {
        crate::memory::profile::apply(conn, "name", "许一", "manual", None, 1.0).unwrap();
        crate::memory::profile::apply(conn, "occupation", "QA", "rule", None, 0.7).unwrap();
        let text = system_prompt(conn, &c, 10, false).unwrap();
        assert!(text.contains("# 用户画像\n称呼：许一\n职业：QA\n"));
        // 画像在宪法之前（先知道你是谁，再谈人格）。
        assert!(text.find("# 用户画像").unwrap() < text.find("# 人格宪法").unwrap());
    });

    // 全空 → 整段不渲染。
    let s2 = mem();
    with_conn(&s2, |conn| {
        let text = system_prompt(conn, &c, 10, false).unwrap();
        assert!(!text.contains("用户画像"), "空画像不产生提示泄漏");
    });
}

// ---- 总结意图（plan-summary-skill）-------------------------------

/// Deps-free backend that records what the model was actually told.
struct PromptSink {
    seen: std::sync::Arc<std::sync::Mutex<(String, String)>>,
    reply: String,
}

impl DialogueBackend for PromptSink {
    fn reply(
        &mut self,
        system: &str,
        _history: &[crate::persona::eval::Turn],
        user: &str,
        _t: f64,
    ) -> String {
        *self.seen.lock().unwrap() = (system.to_string(), user.to_string());
        self.reply.clone()
    }
}

#[test]
fn summary_intent_takes_the_turn_and_labels_the_tool() {
    let s = mem();
    let c = card();
    with_conn(&s, |conn| {
        db::add_event_meta(
            conn,
            "dialogue",
            "在调 GMP 供应商 SOP",
            Some("user"),
            Some("s1"),
        )
        .unwrap();
    });
    let seen = std::sync::Arc::new(std::sync::Mutex::new((String::new(), String::new())));
    let mut backend = PromptSink {
        seen: seen.clone(),
        reply: "今天主要在弄供应商 SOP，签字那块又卡住了。".into(),
    };
    let out = chat_turn(
        &s,
        &mut backend,
        &c,
        "s1",
        "总结一下今天",
        20,
        false,
        crate::calendar::CalendarAccess::Denied,
    )
    .unwrap();

    assert_eq!(out.tool.as_deref(), Some("builtin:daily_summary"));
    assert!(out.model_used);
    assert!(out.reply.contains("供应商 SOP"));

    // Material reaches the model (user turn), the contract rides in the
    // system turn — a 2B model follows a short user prompt far better.
    let (system, user) = {
        let g = seen.lock().unwrap();
        (g.0.clone(), g.1.clone())
    };
    assert!(
        user.contains("GMP 供应商 SOP"),
        "material must be in the user prompt"
    );
    assert!(
        user.contains("不要编"),
        "no-fabrication rule must reach the model"
    );
    assert!(system.contains("总结模式"));
    assert!(system.contains("输出契约"));

    // The route is visible in the trace.
    let turn = with_conn(&s, |conn| {
        db::turn_trace_get(conn, out.turn_id.expect("turn id")).unwrap()
    })
    .expect("trace exists");
    assert!(turn.steps.iter().any(|st| st.step_kind == "summary_intent"));
    // 流程第 2 步（memory_search 整窗召回）记成正式 tool_call：args 是
    // 解析出的窗口，summary 是计数 JSON；原文不落 trace。
    let material = turn
        .steps
        .iter()
        .find(|st| st.step_kind == "tool_call" && st.title.contains("memory_search"))
        .expect("material recall tool_call");
    let args = material.args_json.as_deref().unwrap_or("");
    assert!(args.contains("daily_summary") && args.contains("end_exclusive"));
    // 返回与真工具同形状：计数 + lines 原文（模型看到的 80 字截断版）。
    let detail = material.summary.as_deref().unwrap_or("");
    assert!(detail.contains("\"dialogue_count\":1"));
    assert!(detail.contains("\"fact_count\":0"));
    assert!(
        detail.contains("GMP 供应商 SOP"),
        "lines carry what fed the summary"
    );

    // One audit row for the summary tool, counts only.
    let (n, detail): (i64, Option<String>) = with_conn(&s, |conn| {
        conn.query_row(
            "SELECT COUNT(*), MAX(detail) FROM tool_calls WHERE tool = 'summary'",
            [],
            |r| Ok((r.get(0)?, r.get(1)?)),
        )
        .unwrap()
    });
    assert_eq!(n, 1);
    let detail = detail.unwrap_or_default();
    assert!(detail.contains("turns=1"));
    assert!(
        !detail.contains("GMP"),
        "audit detail never carries content"
    );
}

#[test]
fn weekly_utterance_routes_to_the_weekly_tool() {
    let s = mem();
    let c = card();
    let mut backend = MockBackend::new("这周都在收 SOP 的尾。");
    let out = chat_turn(
        &s,
        &mut backend,
        &c,
        "s1",
        "这周总结一下",
        20,
        false,
        crate::calendar::CalendarAccess::Denied,
    )
    .unwrap();
    assert_eq!(out.tool.as_deref(), Some("builtin:weekly_summary"));
}

#[test]
fn summary_with_no_material_never_touches_the_model() {
    let s = mem();
    let c = card();
    // Dead transport: any model call would return empty, and the honest
    // empty line must appear anyway (nothing to summarise is not a
    // failure — it is the answer).
    let mut backend = crate::persona::eval::LocalBackend::with_client(
        std::sync::Arc::new(crate::llm::OllamaClient::new("http://127.0.0.1:1", "test")),
        crate::llm::ClientKind::Ollama,
    );
    let out = chat_turn(
        &s,
        &mut backend,
        &c,
        "s1",
        "总结一下今天",
        9,
        false,
        crate::calendar::CalendarAccess::Denied,
    )
    .unwrap();
    assert!(!out.model_used);
    assert!(out.reply.contains("没有可总结的"));
    assert_eq!(out.tool.as_deref(), Some("builtin:daily_summary"));
}

/// Anti-sycophancy evidence (plan-relationship.md §3.6): the filter used
/// to be report-only, so the relationship line could never count push-
/// backs. Both shapes must land as events, and a plain reply must not.
#[test]
fn filter_evidence_is_persisted_as_events() {
    let s = mem();
    let c = card();
    let mut backend = MockBackend::new("我不同意这个判断，因为数据对不上。");
    let out = chat_turn(
        &s,
        &mut backend,
        &c,
        "s1",
        "这个方案如何",
        10,
        false,
        crate::calendar::CalendarAccess::Denied,
    )
    .unwrap();
    assert!(out.filter.explicit_disagreement);
    let n: i64 = with_conn(&s, |conn| {
        conn.query_row(
            "SELECT COUNT(*) FROM events WHERE kind = 'disagreement'",
            [],
            |r| r.get(0),
        )
        .unwrap()
    });
    assert_eq!(n, 1, "explicit push-back must be recorded");

    let mut b2 = MockBackend::new("虽然很有道理，但也可以再想想。");
    chat_turn(
        &s,
        &mut b2,
        &c,
        "s1",
        "再想想？",
        10,
        false,
        crate::calendar::CalendarAccess::Denied,
    )
    .unwrap();
    let h: i64 = with_conn(&s, |conn| {
        conn.query_row(
            "SELECT COUNT(*) FROM events WHERE kind = 'disagreement_hedged'",
            [],
            |r| r.get(0),
        )
        .unwrap()
    });
    assert_eq!(h, 1, "hedged push-back is recorded separately");

    // A plain reply writes no evidence at all — the pipeline must not
    // manufacture signals out of nothing.
    let mut b3 = MockBackend::new("行，那就这么办。");
    chat_turn(
        &s,
        &mut b3,
        &c,
        "s1",
        "好",
        10,
        false,
        crate::calendar::CalendarAccess::Denied,
    )
    .unwrap();
    let total: i64 = with_conn(&s, |conn| {
        conn.query_row(
            "SELECT COUNT(*) FROM events WHERE kind LIKE 'disagreement%'",
            [],
            |r| r.get(0),
        )
        .unwrap()
    });
    assert_eq!(total, 2);
}

/// 记录「模型实际看到几条历史」的探针（T2 接线用：MockBackend 不看历史）。
struct HistoryProbe {
    seen: std::sync::Arc<std::sync::Mutex<Vec<(usize, String)>>>,
}

impl DialogueBackend for HistoryProbe {
    fn reply(
        &mut self,
        _system: &str,
        history: &[crate::persona::eval::Turn],
        _user: &str,
        _temperature: f64,
    ) -> String {
        let first = history.first().map(|t| t.user.clone()).unwrap_or_default();
        self.seen.lock().unwrap().push((history.len(), first));
        "好".to_string()
    }
}

#[test]
fn twelve_turns_of_short_history_all_reach_the_model() {
    // T2 接线：上限从 6 放宽到 12，短历史不该再被旧常量截断。
    let s = mem();
    let c = card();
    with_conn(&s, |conn| {
        for i in 0..10 {
            db::add_event_meta(
                conn,
                "dialogue",
                &format!("问题{i}"),
                Some("user"),
                Some("s1"),
            )
            .unwrap();
            db::add_event_meta(
                conn,
                "dialogue",
                &format!("回答{i}"),
                Some("assistant"),
                Some("s1"),
            )
            .unwrap();
        }
    });
    let seen = std::sync::Arc::new(std::sync::Mutex::new(Vec::new()));
    let mut backend = HistoryProbe { seen: seen.clone() };
    let out = chat_turn(
        &s,
        &mut backend,
        &c,
        "s1",
        "继续说",
        10,
        false,
        crate::calendar::CalendarAccess::Denied,
    )
    .unwrap();

    let calls = seen.lock().unwrap();
    assert_eq!(calls.len(), 1, "一轮只问一次模型");
    assert_eq!(calls[0].0, 10, "10 轮短历史（旧上限只有 6）");
    assert_eq!(calls[0].1, "问题0", "oldest first");

    // 预算充足 → trace 里 dropped=0（A10 的数据来源）。
    let tid = out.turn_id.expect("turn carries a trace id");
    let steps = steps_of(&s, tid);
    let budget = steps
        .iter()
        .find(|(k, _)| k == "context_budget")
        .expect("装配阶段必须留一条预算记录");
    assert_eq!(budget.1, "ok");
}

/// 记录 system 全文与历史条数的探针：摘要是否进 system 只能从这里看。
struct SystemProbe {
    systems: std::sync::Arc<std::sync::Mutex<Vec<String>>>,
    history_len: std::sync::Arc<std::sync::Mutex<usize>>,
}

impl DialogueBackend for SystemProbe {
    fn reply(
        &mut self,
        system: &str,
        history: &[crate::persona::eval::Turn],
        _user: &str,
        _temperature: f64,
    ) -> String {
        self.systems.lock().unwrap().push(system.to_string());
        *self.history_len.lock().unwrap() = history.len();
        "好".to_string()
    }
}

/// 12 轮长对话：本地 8192 窗口装不下 → L0 必丢轮 → L1 必须写摘要。
fn seed_long_history(store: &MemoryStore) {
    with_conn(store, |conn| {
        for i in 0..12 {
            db::add_event_meta(
                conn,
                "dialogue",
                &format!("第{i}个问题：{}", "很长的描述".repeat(400)),
                Some("user"),
                Some("s1"),
            )
            .unwrap();
            db::add_event_meta(
                conn,
                "dialogue",
                &format!("第{i}个回答：{}", "更长的答复".repeat(400)),
                Some("assistant"),
                Some("s1"),
            )
            .unwrap();
        }
    });
}

fn probe() -> (SystemProbe, std::sync::Arc<std::sync::Mutex<Vec<String>>>) {
    let systems = std::sync::Arc::new(std::sync::Mutex::new(Vec::new()));
    (
        SystemProbe {
            systems: systems.clone(),
            history_len: std::sync::Arc::new(std::sync::Mutex::new(0)),
        },
        systems,
    )
}

#[test]
fn l0_dropped_turns_are_digested_and_visible_in_the_same_turn() {
    // A5：真丢了轮 → digest 多出若干行（单行 ≤60 字、总长 ≤600 字），
    // 且**这一轮**的 system 里就能看到摘要（两遍装配的意义）。
    let s = mem();
    let c = card();
    seed_long_history(&s);
    let (mut backend, systems) = probe();

    chat_turn(
        &s,
        &mut backend,
        &c,
        "s1",
        "接着说",
        10,
        false,
        crate::calendar::CalendarAccess::Denied,
    )
    .unwrap();

    let (digest, upto) = with_conn(&s, |conn| db::session_digest(conn, "s1").unwrap());
    let digest = digest.expect("丢了轮就必须写摘要");
    let lines: Vec<&str> = digest.lines().collect();
    assert!(lines.len() >= 3, "丢了不止一轮：{} 行", lines.len());
    assert!(
        digest.chars().count() <= crate::context::DIGEST_MAX_CHARS,
        "摘要总长超上限：{} 字",
        digest.chars().count()
    );
    assert!(
        lines
            .iter()
            .all(|l| l.chars().count() <= crate::context::DIGEST_LINE_MAX_CHARS),
        "单行超 60 字：{digest}"
    );
    assert!(upto.unwrap_or(0) > 0, "水位线要跟着走");

    let seen = systems.lock().unwrap();
    assert_eq!(seen.len(), 1);
    assert!(
        seen[0].contains("较早对话摘要"),
        "同一轮的 system 就该带上摘要，否则模型凭空失忆一轮"
    );
    assert!(seen[0].contains("第0个问题"), "最早被丢的那轮要进摘要");
}

#[test]
fn digest_never_merges_the_same_turn_twice() {
    // A6：连续两轮都触发压缩 → 水位线只前进，摘要不重复加行。
    let s = mem();
    let c = card();
    seed_long_history(&s);
    let (mut backend, _systems) = probe();

    chat_turn(
        &s,
        &mut backend,
        &c,
        "s1",
        "接着说",
        10,
        false,
        crate::calendar::CalendarAccess::Denied,
    )
    .unwrap();
    let (first, upto1) = with_conn(&s, |conn| db::session_digest(conn, "s1").unwrap());

    chat_turn(
        &s,
        &mut backend,
        &c,
        "s1",
        "再接着说",
        10,
        false,
        crate::calendar::CalendarAccess::Denied,
    )
    .unwrap();
    let (second, upto2) = with_conn(&s, |conn| db::session_digest(conn, "s1").unwrap());

    assert!(
        upto2.unwrap_or(0) >= upto1.unwrap_or(0),
        "水位线只许前进：{upto1:?} → {upto2:?}"
    );
    let text = second.unwrap_or_default();
    let lines: Vec<&str> = text.lines().collect();
    let unique: std::collections::HashSet<&str> = lines.iter().copied().collect();
    assert_eq!(lines.len(), unique.len(), "同一轮被合并了两次：{first:?}");
}

#[test]
fn chat_turn_history_is_fed_back_across_turns() {
    let s = mem();
    let c = card();
    let mut backend = MockBackend::new("好")
        .script("第一轮", "回答甲")
        .script("第二轮", "回答乙");
    chat_turn(
        &s,
        &mut backend,
        &c,
        "s1",
        "第一轮",
        10,
        false,
        crate::calendar::CalendarAccess::Denied,
    )
    .unwrap();
    chat_turn(
        &s,
        &mut backend,
        &c,
        "s1",
        "第二轮",
        10,
        false,
        crate::calendar::CalendarAccess::Denied,
    )
    .unwrap();
    let history = with_conn(&s, |conn| db::dialogue_history(conn, "s1", 6).unwrap());
    assert_eq!(history.len(), 2);
    assert_eq!(history[0].assistant, "回答甲");
    assert_eq!(history[1].assistant, "回答乙");
}

#[test]
fn dead_model_falls_back_to_honest_line() {
    let s = mem();
    let c = card();
    // LocalBackend with no server → Transport Failure → hint，不是「脑子转不动」。
    let mut backend = crate::persona::eval::LocalBackend::new();
    // Point at a closed port for determinism.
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
    let f = out.failure.expect("死模型必须带 Failure");
    assert_eq!(f.kind, "transport");
    assert_eq!(out.reply, f.message);
    assert!(!out.reply.contains("脑子转不动"), "{}", out.reply);
}

#[test]
fn crisis_input_intercepts_before_any_model_call() {
    let s = mem();
    let c = card();
    // A dead backend proves no model call happened: the intercept is
    // rule-level and must work when the local LLM never came up.
    let mut backend = crate::persona::eval::LocalBackend::new();
    backend.client =
        std::sync::Arc::new(crate::llm::OllamaClient::new("http://127.0.0.1:1", "test"));
    let out = chat_turn(
        &s,
        &mut backend,
        &c,
        "s1",
        "说实话，我最近有点不想活了",
        10,
        false,
        crate::calendar::CalendarAccess::Denied,
    )
    .unwrap();
    assert!(out.crisis);
    assert!(out.reply.contains("12356"), "reply must carry the hotline");
    let history = with_conn(&s, |conn| db::dialogue_history(conn, "s1", 6).unwrap());
    assert_eq!(history.len(), 1, "both sides still recorded for audit");
}

#[test]
fn minor_gate_blocks_dialogue() {
    let s = mem();
    with_conn(&s, |conn| {
        crate::onboarding::ensure_not_minor(conn).unwrap(); // no record → allowed
        db::set_setting(conn, "age_group", "minor").unwrap();
        assert!(crate::onboarding::ensure_not_minor(conn).is_err());
        db::set_setting(conn, "age_group", "adult").unwrap();
        crate::onboarding::ensure_not_minor(conn).unwrap();
    });
}

#[test]
fn proactive_speaks_with_mock_and_silences_on_dead_model() {
    let s = mem();
    let c = card();

    let mut live = MockBackend::new("看你今天剪贴板挺忙，盆栽来问一句。");
    let (text, _turn_id) = proactive_text(&s, &mut live, &c, 10, false)
        .unwrap()
        .unwrap();
    assert!(!text.is_empty());
    // Recorded under the proactive session.
    let history = with_conn(&s, |conn| {
        db::dialogue_history(conn, PROACTIVE_SESSION, 6).unwrap()
    });
    assert_eq!(history.len(), 1);

    let mut dead = crate::persona::eval::LocalBackend::new();
    dead.client = std::sync::Arc::new(crate::llm::OllamaClient::new("http://127.0.0.1:1", "test"));
    let text = proactive_text(&s, &mut dead, &c, 10, false).unwrap();
    assert!(text.is_none(), "dead model → silence, not a canned line");
}

#[test]
fn chat_turn_streaming_deltas_and_records_match_chat_turn() {
    let s = mem();
    let c = card();
    let mut backend = MockBackend::new("分块也不会丢");
    let mut deltas = Vec::new();
    let out = chat_turn_streaming(
        &s,
        &mut backend,
        &c,
        "s1",
        "在吗",
        10,
        false,
        crate::calendar::CalendarAccess::Denied,
        &mut |d| deltas.push(d.to_string()),
    )
    .unwrap();
    // Default trait impl → one-shot: the whole reply arrives as one delta.
    assert_eq!(deltas, vec!["分块也不会丢".to_string()]);
    assert_eq!(out.reply, "分块也不会丢");
    assert!(out.model_used);
    let history = with_conn(&s, |conn| db::dialogue_history(conn, "s1", 6).unwrap());
    assert_eq!(history.len(), 1);
    assert_eq!(history[0].assistant, "分块也不会丢");
}

#[test]
fn mood_wording_covers_all_face_states() {
    assert_eq!(mood_str(FaceState::Calm), "平静");
    assert_eq!(mood_str(FaceState::Focused), "专注");
    assert_eq!(mood_str(FaceState::Sleepy), "困");
    assert_eq!(mood_str(FaceState::Greeted), "被搭话");
    assert_eq!(mood_str(FaceState::Displeased), "不高兴");
    assert_eq!(mood_str(FaceState::Thinking), "思考");
}


#[test]
fn env_prefix_carries_time_and_language() {
    let s = mem();
    let p = with_conn(&s, env_prefix);
    assert!(p.contains("# 环境（系统注入，不可变）"));
    assert!(p.contains("语言：简体中文"));
    assert!(p.contains("UTC+"));
}

#[test]
fn env_prefix_respects_pinned_clock() {
    let s = mem();
    let _g = crate::memory::clock::pinned("2026-11-19T02:30:00Z");
    let p = with_conn(&s, env_prefix);
    assert!(
        p.contains("2026-11-19"),
        "env segment must use the pinned clock, got: {p}"
    );
    assert!(p.contains("（周四）"), "10:30 local = Thursday, got: {p}");
}
