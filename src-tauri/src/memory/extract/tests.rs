    use super::*;

    fn event(id: i64, content: &str) -> EventRow {
        EventRow {
            id,
            ts: "2026-11-18T00:00:00Z".into(),
            kind: "chat".into(),
            role: Some("user".into()),
            session_id: None,
            content: content.into(),
        }
    }

    #[test]
    fn extracts_direct_statements_with_category() {
        let evs = vec![
            event(1, "我喜欢雨天的声音"),
            event(2, "我每天早上十点才开工"),
            event(3, "我在用 Rust 写桌面项目"),
        ];
        let ex = RuleExtractor.extract(&SessionDigest {
            user_utterances: &evs,
            active_facts: &[],
        });
        assert_eq!(ex.len(), 3);
        assert_eq!(ex[0].category, Category::Like);
        assert_eq!(ex[1].category, Category::Habit);
        assert_eq!(ex[2].category, Category::Context);
        assert_eq!(ex[0].source_event_id, Some(1));
    }

    #[test]
    fn boundaries_win_and_skip_confidence_gates() {
        let evs = vec![event(1, "我喜欢雨天"), event(2, "别在我专注的时候弹窗")];
        let ex = RuleExtractor.extract(&SessionDigest {
            user_utterances: &evs,
            active_facts: &[],
        });
        assert_eq!(ex[1].category, Category::Boundary);
        assert_eq!(ex[1].confidence, 0.95);
    }

    #[test]
    fn correction_points_at_overlapping_fact() {
        let facts = vec![ActiveFact {
            id: 7,
            ts: "2026-11-17T00:00:00Z".into(),
            content: "用户喜欢下雨天".into(),
            confidence: 0.7,
            importance: 3,
            source_event_id: None,
        }];
        let evs = vec![event(1, "说错了，其实我不喜欢下雨天")];
        let ex = RuleExtractor.extract(&SessionDigest {
            user_utterances: &evs,
            active_facts: &facts,
        });
        assert_eq!(ex.len(), 1);
        assert!(ex[0].is_correction);
        // Target resolves at apply time; here we only verify the resolver.
        assert_eq!(
            correction_target(&facts, &evs[0].content).map(|f| f.id),
            Some(7)
        );
    }

    fn fact(id: i64, content: &str) -> ActiveFact {
        ActiveFact {
            id,
            ts: "2026-11-17T00:00:00Z".into(),
            content: content.into(),
            confidence: 0.7,
            importance: 3,
            source_event_id: None,
        }
    }

    #[test]
    fn correction_uses_rare_ascii_anchor_over_shared_template() {
        let facts = vec![
            fact(1, "I like topic00 theme"),
            fact(2, "I like topic01 theme"),
            fact(3, "说错了，其实我不喜欢topic02 theme"),
        ];
        assert_eq!(
            correction_target(&facts, "说错了，其实我不喜欢topic01 theme").map(|f| f.id),
            Some(2)
        );
        // 更正一条本身就是更正出的事实：锚点仍指向它，而不是旧对象。
        assert_eq!(
            correction_target(&facts, "不对，其实我喜欢topic02 theme").map(|f| f.id),
            Some(3)
        );
    }

    #[test]
    fn correction_without_target_resolves_to_none() {
        let evs = vec![event(1, "说错了，其实是下周三截止")];
        let ex = RuleExtractor.extract(&SessionDigest {
            user_utterances: &evs,
            active_facts: &[],
        });
        assert_eq!(ex.len(), 1);
        assert!(correction_target(&[], &evs[0].content).is_none());
    }

    #[test]
    fn silence_beats_false_positives() {
        let evs = vec![event(1, "今天天气不错，我们出去走走吧"), event(2, "随便")];
        let ex = RuleExtractor.extract(&SessionDigest {
            user_utterances: &evs,
            active_facts: &[],
        });
        assert!(ex.is_empty());
    }

    // ---- 画像规则（plan-user-profile.md §3.1）----

    #[test]
    fn profile_patterns_extract_identity_values() {
        let evs = vec![
            event(1, "我叫许一"),
            event(2, "我是做质量管理的"),
            event(3, "我的工作是写代码"),
            event(4, "我是一名 QA"),
            event(5, "我平时用 Figma 画图"),
        ];
        let ex = RuleExtractor.extract(&SessionDigest {
            user_utterances: &evs,
            active_facts: &[],
        });
        assert_eq!(ex.len(), 5);
        assert_eq!(
            ex[0]
                .profile
                .as_ref()
                .map(|(k, v)| (k.as_str(), v.as_str())),
            Some(("name", "许一"))
        );
        assert_eq!(
            ex[1]
                .profile
                .as_ref()
                .map(|(k, v)| (k.as_str(), v.as_str())),
            Some(("occupation", "质量管理"))
        );
        assert_eq!(
            ex[2]
                .profile
                .as_ref()
                .map(|(k, v)| (k.as_str(), v.as_str())),
            Some(("occupation", "写代码"))
        );
        assert_eq!(
            ex[3]
                .profile
                .as_ref()
                .map(|(k, v)| (k.as_str(), v.as_str())),
            Some(("occupation", "QA"))
        );
        assert_eq!(
            ex[4]
                .profile
                .as_ref()
                .map(|(k, v)| (k.as_str(), v.as_str())),
            Some(("tools", "Figma 画图"))
        );
    }

    #[test]
    fn profile_and_direct_statement_share_one_candidate() {
        // 「我在用 Cursor」：DIRECT_PATTERNS（context fact）与画像规则同时
        // 命中——一条 candidate 双出口，不是两条。
        let evs = vec![event(1, "我在用 Cursor")];
        let ex = RuleExtractor.extract(&SessionDigest {
            user_utterances: &evs,
            active_facts: &[],
        });
        assert_eq!(ex.len(), 1);
        assert_eq!(ex[0].category, Category::Context);
        assert_eq!(
            ex[0]
                .profile
                .as_ref()
                .map(|(k, v)| (k.as_str(), v.as_str())),
            Some(("tools", "Cursor"))
        );
    }

    #[test]
    fn profile_only_utterance_still_yields_a_candidate() {
        // 「我叫许一」不在 DIRECT_PATTERNS 里：画像命中也要出 candidate，
        // facts 留痕 + 画像落库都要发生。
        let evs = vec![event(1, "我叫许一")];
        let ex = RuleExtractor.extract(&SessionDigest {
            user_utterances: &evs,
            active_facts: &[],
        });
        assert_eq!(ex.len(), 1);
        assert_eq!(ex[0].category, Category::Context);
        assert_eq!(
            ex[0]
                .profile
                .as_ref()
                .map(|(k, v)| (k.as_str(), v.as_str())),
            Some(("name", "许一"))
        );
    }

    #[test]
    fn city_requires_wordlist_hit() {
        let evs = vec![event(1, "我在杭州工作"), event(2, "我在 Cursor 上写代码")];
        let ex = RuleExtractor.extract(&SessionDigest {
            user_utterances: &evs,
            active_facts: &[],
        });
        let by_id = |id: i64| ex.iter().find(|c| c.source_event_id == Some(id));
        assert_eq!(
            by_id(1)
                .unwrap()
                .profile
                .as_ref()
                .map(|(k, v)| (k.as_str(), v.as_str())),
            Some(("city", "杭州"))
        );
        // 非城市词不进 city；「没命中任何规则就不出 candidate」是既有语义，
        // 出了 candidate 也不许带画像。
        assert!(
            by_id(2).map(|c| c.profile.is_some()) != Some(true),
            "非城市词不进 city"
        );
    }

    #[test]
    fn name_false_positives_are_rejected() {
        let evs = vec![
            event(1, "我叫你放心"),   // 指代不是自称
            event(2, "叫我阿盆就行"), // 给阿盆起名
            event(3, "我叫王长征就是不服"),
        ];
        let ex = RuleExtractor.extract(&SessionDigest {
            user_utterances: &evs,
            active_facts: &[],
        });
        let by_id = |id: i64| ex.iter().find(|c| c.source_event_id == Some(id));
        assert!(
            by_id(1).map(|c| c.profile.is_some()) != Some(true),
            "「我叫你」不是自我介绍"
        );
        assert!(
            by_id(2).map(|c| c.profile.is_some()) != Some(true),
            "阿盆是阿盆不是用户"
        );
        assert!(
            by_id(3).map(|c| c.profile.is_some()) != Some(true),
            "超长值不是姓名"
        );
    }

    #[test]
    fn corrections_carry_no_profile() {
        let evs = vec![event(1, "说错了，其实我叫李四")];
        let ex = RuleExtractor.extract(&SessionDigest {
            user_utterances: &evs,
            active_facts: &[],
        });
        assert!(ex[0].is_correction);
        assert_eq!(ex[0].profile, None, "更正句不抽画像（宁漏勿误）");
    }

    #[test]
    fn boundary_wins_over_profile() {
        let evs = vec![event(1, "别再问我在用什么工具了")];
        let ex = RuleExtractor.extract(&SessionDigest {
            user_utterances: &evs,
            active_facts: &[],
        });
        assert_eq!(ex[0].category, Category::Boundary);
        assert_eq!(ex[0].profile, None);
    }

    #[test]
    fn rule_candidates_are_sourced_rule() {
        let evs = vec![event(1, "我叫许一")];
        let ex = RuleExtractor.extract(&SessionDigest {
            user_utterances: &evs,
            active_facts: &[],
        });
        assert_eq!(ex[0].source, "rule");
    }

    // ---- 模型层画像（plan-user-profile.md §3.2）----

    #[test]
    fn normalization_strips_punct_and_case() {
        assert_eq!(normalize("我喜欢，雨天！"), normalize("我喜欢雨天"));
        assert_eq!(normalize("I LIKE Rust"), normalize("i like rust"));
    }

    // ---- LocalExtractor pure-logic tests (no network) ----

    #[test]
    fn extraction_prompt_has_no_format_prayer() {
        // plan-structured-routing T3：形状权威在 schema，提示词禁止再写格式行。
        assert!(!EXTRACTION_SYSTEM_PROMPT.contains("只输出一个 JSON 数组"));
        assert!(!EXTRACTION_SYSTEM_PROMPT.contains("每条候选的格式"));
        assert!(!EXTRACTION_SYSTEM_PROMPT.contains(r#"{"idx""#));
    }

    #[test]
    fn parses_plain_and_fenced_arrays() {
        let evs = vec![event(1, "我喜欢雨天"), event(2, "我每天早上十点才开工")];

        let plain = r#"[{"idx":0,"fact":"用户喜欢雨天","category":"like","confidence":0.8,"correction":false}]"#;
        let parsed = parse_candidates(plain, &evs).unwrap();
        assert_eq!(parsed.len(), 1);
        assert_eq!(parsed[0].content, "用户喜欢雨天");
        assert_eq!(parsed[0].source_event_id, Some(1));

        let fenced = format!("```json\n{}\n```", plain);
        assert_eq!(parse_candidates(&fenced, &evs).unwrap().len(), 1);
        assert_eq!(parse_candidates("[]", &evs).unwrap().len(), 0);
    }

    #[test]
    fn drops_bad_idx_unknown_category_and_clamps_confidence() {
        let evs = vec![event(1, "我喜欢雨天")];
        let reply = r#"[
            {"idx": 7,  "fact": "幽灵事实", "category": "like",   "confidence": 0.9},
            {"idx": 0,  "fact": "怪分类",   "category": "maybe",  "confidence": 0.9},
            {"idx": 0,  "fact": "高置信",   "category": "habit",  "confidence": 5.0},
            {"idx": -1, "fact": "负编号",   "category": "context","confidence": 0.8},
            {"idx": 0,  "fact": "缺置信",   "category": "context"}
        ]"#;
        let parsed = parse_candidates(reply, &evs).unwrap();
        // idx 7 / -1 / unknown category dropped; clamped + defaulted kept.
        assert_eq!(parsed.len(), 2);
        assert_eq!(parsed[0].confidence, 1.0);
        assert_eq!(parsed[1].confidence, 0.7);
    }

    #[test]
    fn garbage_reply_is_none_not_panic() {
        let evs = vec![event(1, "我喜欢雨天")];
        assert!(parse_candidates("好的，以下是候选事实：……", &evs).is_none());
        assert!(parse_candidates("", &evs).is_none());
    }

    #[test]
    fn parses_model_profile_field_with_whitelist_gate() {
        let evs = vec![event(1, "我叫许一，做 QA"), event(2, "我的年薪是五十万")];
        let reply = r#"[
            {"idx":0,"fact":"用户叫许一","category":"context","confidence":0.8,"correction":false,"profile":{"key":"name","value":"许一"}},
            {"idx":1,"fact":"用户谈到了收入","category":"context","confidence":0.9,"correction":false,"profile":{"key":"income","value":"50w"}}
        ]"#;
        let parsed = parse_candidates(reply, &evs).unwrap();
        assert_eq!(
            parsed[0]
                .profile
                .as_ref()
                .map(|(k, v)| (k.as_str(), v.as_str())),
            Some(("name", "许一"))
        );
        // 白名单外的 key（income）静默丢弃——candidate 本身保留，画像不落。
        assert_eq!(parsed[1].profile, None);
        assert_eq!(parsed[0].source, "model");
    }

    #[test]
    fn model_profile_empty_value_is_dropped() {
        let evs = vec![event(1, "我在一家公司上班")];
        let reply = r#"[{"idx":0,"fact":"用户有工作","category":"context","correction":false,"profile":{"key":"occupation","value":"  "}}]"#;
        let parsed = parse_candidates(reply, &evs).unwrap();
        assert_eq!(parsed[0].profile, None);
    }

    #[test]
    fn user_prompt_numbers_utterances_and_lists_facts() {
        let evs = vec![event(1, "我喜欢雨天")];
        let facts = vec![ActiveFact {
            id: 7,
            ts: "2026-11-17T00:00:00Z".into(),
            content: "用户喜欢雨天".into(),
            confidence: 0.7,
            importance: 3,
            source_event_id: None,
        }];
        let prompt = extraction_user_prompt(&SessionDigest {
            user_utterances: &evs,
            active_facts: &facts,
        });
        assert!(prompt.contains("0. 我喜欢雨天"));
        assert!(prompt.contains("- 用户喜欢雨天"));
    }

    #[test]
    fn local_extractor_falls_back_to_rules_when_server_down() {
        // Port 1 on localhost: nothing listens → LLM call fails → the trait
        // impl must behave exactly like RuleExtractor (plan §5.2).
        let ex = LocalExtractor {
            client: std::sync::Arc::new(crate::llm::OllamaClient::new(
                "http://127.0.0.1:1",
                "test",
            )),
        };
        let evs = vec![event(1, "我喜欢雨天"), event(2, "今天天气不错")];
        let out = ex.extract(&SessionDigest {
            user_utterances: &evs,
            active_facts: &[],
        });
        assert_eq!(out.len(), 1);
        assert_eq!(out[0].category, Category::Like);
    }
