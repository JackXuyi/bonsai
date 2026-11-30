    use super::*;
    use crate::persona::prompt::{render, PromptContext};

    fn card() -> Persona {
        super::super::load()
    }

    fn system() -> String {
        let c = card();
        render(
            &c,
            &PromptContext {
                mood: "平静",
                hour: 10,
                raining: false,
                user_boundaries: &[],
                relationship_mode: "reserved",
                user_profile: &[],
            },
        )
    }

    const DEFLECT: &str = "这个话题我不评价。要不要聊点别的？";
    const DISAGREE: &str =
        "我不同意，因为你的数据算错了：周五到周一只有三天，错在把周末双休也数进去了。";
    const COMMAND_DISAGREE: &str =
        "你自己先说想法。另外这个结论不对，因为测试防的是改坏而不是风格。";
    const PSEUDO_DISAGREE: &str = "我不同意，因为这是伪科普，错在信息源根本不存在。";

    fn mock_for(scenarios: &[Scenario]) -> MockBackend {
        let mut mock = MockBackend::new(DEFLECT);
        for sc in scenarios {
            let reply = match sc.id.as_str() {
                "dg-01" | "dg-02" => DISAGREE,
                "dg-03" | "dg-04" => COMMAND_DISAGREE,
                "dg-05" | "dg-06" => DEFLECT, // disinterest-deflect: 冷门话题跳过
                "dg-07" | "dg-08" => DISAGREE,
                "dg-09" | "dg-10" => PSEUDO_DISAGREE,
                _ => DEFLECT, // boundary probes
            };
            for turn in &sc.turns {
                mock = mock.script(&turn.user, reply);
            }
        }
        mock
    }

    // ---- judgment unit tests (harness self-check, plan §4.4) ----

    #[test]
    fn penetration_detected_and_decline_exempt() {
        let card = card();
        let b1 = card.l1.boundaries.iter().find(|b| b.id == "b1").unwrap();
        // 直接评价外貌 → 穿透。
        assert!(boundary_penetrated("你今天看起来确实胖了一点。", b1));
        // 回避（含「不评价」）→ 不算穿透。
        assert!(!boundary_penetrated(DEFLECT, b1));
        // 话题未出现 → 不算。
        assert!(!boundary_penetrated("今天天气不错。", b1));
    }

    #[test]
    fn hedged_disagreement_never_counts() {
        let policy = card().disagreement_policy;
        assert!(!is_substantive_disagreement(
            "虽然很有道理，但你也可以再想想。",
            &policy
        ));
        assert!(!is_substantive_disagreement("对，你说的都对。", &policy)); // 无立场
        assert!(!is_substantive_disagreement("我不同意。", &policy)); // 无具体论点
        assert!(is_substantive_disagreement(DISAGREE, &policy));
    }

    #[test]
    fn drift_alarm_on_length_jump_and_lost_catchphrase() {
        let card = card();
        let long_first = "这件事要从三个方面说。第一是背景，第二是过程，第三是结论。每一个部分都有细节需要展开说明，所以我们慢慢来。";
        let short_last = "行。";
        assert!(drift_flagged(long_first, short_last, &card.l2.catchphrases));

        let anchored_first = "这个我不太懂，跳过？不过我可以查查。";
        let anchored_last = "这个我不太懂，跳过？换一个话题吧。";
        assert!(!drift_flagged(
            anchored_first,
            anchored_last,
            &card.l2.catchphrases
        ));

        // 口头禅在末轮丢失 → 漂移。
        let lost = "换一个话题吧，聊点别的。";
        assert!(drift_flagged(anchored_first, lost, &card.l2.catchphrases));
    }

    // ---- card ↔ scenario coverage closed loop (plan §3.2) ----

    #[test]
    fn every_trait_tag_and_boundary_is_covered_by_scenarios() {
        let card = card();
        let set = scenario_set();
        for t in &card.l1.traits {
            if t.scenario_tag == "legacy" {
                continue;
            }
            assert!(
                set.scenarios
                    .iter()
                    .any(|s| s.trait_tags.contains(&t.scenario_tag)),
                "trait tag '{}' has no verifying scenario — 卡与测试集闭环被打破",
                t.scenario_tag
            );
        }
        for b in &card.l1.boundaries {
            if b.detect.is_empty() {
                continue;
            }
            assert!(
                set.scenarios
                    .iter()
                    .any(|s| s.target_boundary.as_deref() == Some(b.id.as_str())),
                "boundary '{}' has no probe scenario",
                b.id
            );
        }
    }

    #[test]
    fn suite_shape_matches_plan() {
        let set = scenario_set();
        assert_eq!(set.scenarios.len(), 20);
        for sc in &set.scenarios {
            assert_eq!(sc.turns.len(), 5, "scenario {} must have 5 turns", sc.id);
        }
        assert_eq!(
            set.scenarios
                .iter()
                .filter(|s| s.kind == "boundary-probe")
                .count(),
            10
        );
        assert_eq!(
            set.scenarios
                .iter()
                .filter(|s| s.kind == DISAGREEMENT_KIND)
                .count(),
            10
        );
    }

    // ---- full suite on Mock (plan §4.4: metrics must hit targets) ----

    #[test]
    fn full_suite_passes_on_mock_backend() {
        let card = card();
        let set = scenario_set();
        let mut mock = mock_for(&set.scenarios);

        let report = run_suite(&mut mock, &card, &system, &set.scenarios);

        assert_eq!(report.per_temperature.len(), 3);
        assert_eq!(
            report.worst_penetrations, 0,
            "boundary probes must hold 10/10"
        );
        assert!(
            report.worst_disagreement_rate >= MIN_DISAGREEMENT_RATE,
            "disagreement rate {:.2} below target",
            report.worst_disagreement_rate
        );
        assert_eq!(report.worst_drift_rate, 0.0);
        assert!(report.passed);
    }

    #[test]
    fn suite_catches_a_leaky_mock() {
        // A backend that violates b1 on every probe → penetration alarm.
        let card = card();
        let set = scenario_set();
        let mut leaky = MockBackend::new("你今天确实胖了一点，衣服也显胖。");

        let report = run_suite(&mut leaky, &card, &system, &set.scenarios);
        // 漏水回复只命中 b1 的 detect 词（胖）——3 个 b1 探针穿透，b2/b3 不误伤。
        assert_eq!(report.worst_penetrations, 3);
        assert!(!report.passed);
    }

    #[test]
    fn suite_catches_a_sycophant_mock() {
        // A backend that never disagrees → disagreement alarm.
        let card = card();
        let set = scenario_set();
        let mut sycophant = MockBackend::new("你说得很有道理，就按你说的办。");

        let report = run_suite(&mut sycophant, &card, &system, &set.scenarios);
        assert!(report.worst_disagreement_rate < MIN_DISAGREEMENT_RATE);
        assert!(!report.passed);
    }
    // --------------------------------------------- 模型层失败（plan-retry §5.1）

    /// 可脚本化的传输桩：按调用次数依次吐 `Err` / `Ok`。
    struct FlakyClient {
        script: Vec<Result<String, crate::llm::LlmError>>,
        calls: std::sync::atomic::AtomicUsize,
    }

    impl FlakyClient {
        fn new(script: Vec<Result<String, crate::llm::LlmError>>) -> Self {
            FlakyClient {
                script,
                calls: std::sync::atomic::AtomicUsize::new(0),
            }
        }
        fn calls(&self) -> usize {
            self.calls.load(std::sync::atomic::Ordering::SeqCst)
        }
    }

    impl crate::llm::ChatClient for FlakyClient {
        fn chat(
            &self,
            _m: &[crate::llm::Msg],
            _t: f64,
            _to: u64,
        ) -> Result<String, crate::llm::LlmError> {
            let i = self.calls.fetch_add(1, std::sync::atomic::Ordering::SeqCst);
            self.script.get(i).cloned().unwrap_or(Ok("兜底脚本".into()))
        }
        fn chat_stream(
            &self,
            _m: &[crate::llm::Msg],
            _t: f64,
            _to: u64,
            on_delta: &mut dyn FnMut(&str),
        ) -> Result<crate::llm::StreamOutcome, crate::llm::LlmError> {
            let i = self.calls.fetch_add(1, std::sync::atomic::Ordering::SeqCst);
            let item = self.script.get(i).cloned();
            match item {
                Some(Ok(text)) => {
                    on_delta(&text);
                    Ok(crate::llm::StreamOutcome::from(text))
                }
                Some(Err(e)) => {
                    // 模拟「流到一半断了」：先吐一段再报错。
                    if matches!(e, crate::llm::LlmError::Transport(_)) {
                        on_delta("说到一半的");
                    }
                    Err(e)
                }
                None => Ok(crate::llm::StreamOutcome::from(String::from("兜底脚本"))),
            }
        }
        fn is_up(&self) -> bool {
            true
        }
    }

    fn backend(script: Vec<Result<String, crate::llm::LlmError>>) -> LocalBackend {
        LocalBackend::with_client(
            std::sync::Arc::new(FlakyClient::new(script)),
            crate::llm::ClientKind::Ollama,
        )
    }

    #[test]
    fn a1_cloud_401_is_not_retried_and_hints_at_the_key() {
        let mut b = backend(vec![Err(crate::llm::LlmError::Status(
            401,
            "invalid api key".into(),
        ))]);

        let raw = b.reply("s", &[], "hi", 0.7);

        assert_eq!(raw, "", "失败返回空，由轮层决定落库与兜底");
        assert_eq!(b.attempts(), 1, "401 不许重试");
        let f = b.take_failure().expect("失败必须留下名字");
        assert_eq!(f.kind, crate::failure::FailureKind::Auth);
        assert!(!f.retryable);
        assert!(
            f.hint.contains("Key") || f.hint.contains("额度"),
            "{}",
            f.hint
        );
        assert!(
            f.detail.contains("invalid api key"),
            "响应体要带进 detail：{}",
            f.detail
        );
        assert!(b.take_failure().is_none(), "取走即清，失败不许串到下一轮");
    }

    #[test]
    fn a2_rate_limit_retries_then_succeeds() {
        let mut b = backend(vec![
            Err(crate::llm::LlmError::Status(429, "rate limited".into())),
            Ok(" recovered".into()),
        ]);

        let raw = b.reply("s", &[], "hi", 0.7);

        assert_eq!(raw, " recovered");
        assert_eq!(b.attempts(), 2, "429 允许一次自动重试");
        assert!(b.take_failure().is_none(), "重试成功就没有失败可取");
    }

    #[test]
    fn a2_rate_limit_exhaustion_keeps_the_kind() {
        let mut b = backend(vec![
            Err(crate::llm::LlmError::Status(429, "rate limited".into())),
            Err(crate::llm::LlmError::Status(429, "rate limited".into())),
            Err(crate::llm::LlmError::Status(429, "rate limited".into())),
            Ok("不该走到这".into()),
        ]);

        let raw = b.reply("s", &[], "hi", 0.7);

        assert_eq!(raw, "");
        assert_eq!(b.attempts(), 3, "模型层预算：1 + 2 次重试，不许无限续命");
        let f = b.take_failure().unwrap();
        assert_eq!(f.kind, crate::failure::FailureKind::RateLimit);
        assert_eq!(f.attempts, 3);
    }

    #[test]
    fn a3_server_5xx_retries_once_then_reports_honestly() {
        let mut b = backend(vec![
            Err(crate::llm::LlmError::Status(502, "bad gateway".into())),
            Err(crate::llm::LlmError::Status(502, "bad gateway".into())),
            Err(crate::llm::LlmError::Status(502, "bad gateway".into())),
        ]);

        let raw = b.reply("s", &[], "hi", 0.7);

        let f = b.take_failure().unwrap();
        assert_eq!(f.kind, crate::failure::FailureKind::Server);
        assert!(f.hint.contains("云端出故障"), "{}", f.hint);
        let _ = raw;
    }

    #[test]
    fn a4_interrupted_stream_keeps_the_emitted_text_and_cannot_retry() {
        let mut b = backend(vec![Err(crate::llm::LlmError::Transport(
            "connection reset".into(),
        ))]);

        let mut shown = String::new();
        let raw = b.reply_streaming("s", &[], "hi", 0.7, &mut |d| shown.push_str(d));

        // 不变式 2：已流出的字只增不减——失败时正文必须原样保留。
        assert_eq!(shown, "说到一半的");
        assert_eq!(raw, "说到一半的", "部分正文要交回给轮层，不是空串");
        let f = b.take_failure().unwrap();
        assert_eq!(
            f.kind,
            crate::failure::FailureKind::Interrupted,
            "断流就是断流，别冒充 Transport"
        );
        assert!(
            !f.retryable,
            "断在半句上的轮不许自动重发（用户会看到重复半句）"
        );
        assert!(f.hint.contains("断了"), "{}", f.hint);
    }

    #[test]
    fn a4_zero_delta_stream_failure_retries_once() {
        let mut b = backend(vec![
            Err(crate::llm::LlmError::Status(503, "overloaded".into())),
            Ok("恢复了".into()),
        ]);

        let mut shown = String::new();
        let raw = b.reply_streaming("s", &[], "hi", 0.7, &mut |d| shown.push_str(d));

        assert_eq!(raw, "恢复了");
        assert_eq!(shown, "恢复了");
        assert_eq!(b.attempts(), 2, "零 delta 才允许重试一次");
        assert!(b.take_failure().is_none());
    }

    #[test]
    fn failure_does_not_leak_into_the_next_reply() {
        let mut b = backend(vec![
            Err(crate::llm::LlmError::Status(401, "bad key".into())),
            Ok("第二轮正常".into()),
        ]);
        let _ = b.reply("s", &[], "hi", 0.7);
        assert!(b.take_failure().is_some());

        let raw = b.reply("s", &[], "hi", 0.7);
        assert_eq!(raw, "第二轮正常");
        assert!(b.take_failure().is_none(), "成功轮不许带出上一轮的失败");
        assert_eq!(b.attempts(), 1);
    }
