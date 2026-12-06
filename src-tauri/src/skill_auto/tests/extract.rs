use super::*;

#[test]
fn skip_consumes_without_writing_pack() {
    let conn = mem();
    seed_read_task(&conn, "t1", "阅读简历并生成面试题");
    let dir = temp_skills();
    let cand = Candidate {
        task_ids: vec!["t1".into()],
        chain_key: "fs_read".into(),
        explicit: false,
        reason: AdmitReason::Model,
    };
    let client = Scripted(
        r#"{"skip":true,"kind":"episodic_note","layer":"planning","action":"keep","target_id":"","skip_reason":"一次性检索","name":"","description":"","when":"","principle":"","steps":[],"pitfalls":[],"dont":[]}"#
            .into(),
    );
    let status = extract_candidate(&conn, &dir, &cand, &client).unwrap();
    match status {
        ExtractStatus::Skipped(reason) => assert_eq!(reason, "一次性检索"),
        other => panic!("expected skip, got {other:?}"),
    }
    assert!(load_state(&conn).consumed.iter().any(|id| id == "t1"));
    assert!(std::fs::read_dir(&dir).unwrap().next().is_none());
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn extract_writes_slotted_draft_and_skips_near_duplicate() {
    let conn = mem();
    seed_read_task(&conn, "t1", "阅读简历并生成面试题");
    let dir = temp_skills();
    let cand = Candidate {
        task_ids: vec!["t1".into()],
        chain_key: "fs_read".into(),
        explicit: false,
        reason: AdmitReason::Model,
    };
    let raw = draft_json(
        "根据简历整理面试题",
        r#"["读取{路径}时只抽取能支撑结论的经历，不整份照抄","按经历收成题目，丢掉与结论无关的原文"]"#,
        r#"["不要写入材料里的姓名"]"#,
    );
    let status = extract_candidate(&conn, &dir, &cand, &Scripted(raw.clone())).unwrap();
    let id = match status {
        ExtractStatus::Created(r) => r.id,
        other => panic!("expected create, got {other:?}"),
    };
    assert!(id.starts_with("auto-"));
    assert!(!id.contains("flow"));
    let body = std::fs::read_to_string(dir.join(&id).join("SKILL.md")).unwrap();
    assert!(body.contains("## 何时用"));
    assert!(body.contains("## 判断"));
    assert!(body.contains("## 做法"));
    assert!(body.contains("## 易错"));
    assert!(body.contains("## 硬约束"));
    assert!(body.contains("够用即停"));
    assert!(body.contains("{路径}"));
    assert!(!body.contains("/Users/a"));
    let meta = load_meta(&conn);
    assert_eq!(
        meta.get(&id).unwrap().constraints,
        vec!["不要写入材料里的姓名".to_string()]
    );
    assert!((meta.get(&id).unwrap().confidence - 0.7).abs() < f64::EPSILON);

    seed_read_task(&conn, "t2", "阅读简历并生成面试题");
    let again = Candidate {
        task_ids: vec!["t2".into()],
        chain_key: "fs_read".into(),
        explicit: false,
        reason: AdmitReason::Model,
    };
    let status = extract_candidate(&conn, &dir, &again, &Scripted(raw)).unwrap();
    match status {
        ExtractStatus::Updated(r) => {
            assert_eq!(r.id, id);
            let meta = load_meta(&conn);
            let e = meta.get(&id).unwrap();
            assert!(e.source_task_ids.iter().any(|t| t == "t1"));
            assert!(e.source_task_ids.iter().any(|t| t == "t2"));
            assert!(e.last_modified_at.is_some());
        }
        other => panic!("expected merge update, got {other:?}"),
    }
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn explicit_modify_and_keep_actions() {
    let conn = mem();
    seed_read_task(&conn, "t1", "阅读简历并生成面试题");
    let dir = temp_skills();
    let created = draft_json(
        "根据简历整理面试题",
        r#"["读取{路径}时只抽取能支撑结论的经历，不整份照抄","按经历收成题目，丢掉与结论无关的原文"]"#,
        r#"["不要写入材料里的姓名"]"#,
    );
    let cand = Candidate {
        task_ids: vec!["t1".into()],
        chain_key: "fs_read".into(),
        explicit: false,
        reason: AdmitReason::Model,
    };
    let id = match extract_candidate(&conn, &dir, &cand, &Scripted(created)).unwrap() {
        ExtractStatus::Created(r) => r.id,
        other => panic!("expected create, got {other:?}"),
    };

    seed_read_task(&conn, "t2", "再整理一版面试题");
    let modified = format!(
        r#"{{"skip":false,"kind":"methodology","layer":"planning","action":"modify","target_id":"{id}","name":"根据简历整理面试题","description":"当用户给出材料并要求整理成可复用产出时使用","when":"用户要按同一做法再做一次","principle":"先标出材料里真正缺的判断，只补这些缺口，够用即停，再按固定结构成文","steps":["读取{{路径}}时只抽取能支撑结论的经历，不整份照抄","按经历收成题目，丢掉与结论无关的原文","缺经历就标缺口，不编造"],"pitfalls":["不要把这次的检索次数当成以后的固定步数"],"dont":["不要写入材料里的姓名"],"functional":["按{{对象}}核对缺口后再出题"],"atomic":["缺经历就标缺口不要编造"]}}"#
    );
    let cand2 = Candidate {
        task_ids: vec!["t2".into()],
        chain_key: "fs_read".into(),
        explicit: false,
        reason: AdmitReason::Model,
    };
    match extract_candidate(&conn, &dir, &cand2, &Scripted(modified)).unwrap() {
        ExtractStatus::Updated(r) => assert_eq!(r.id, id),
        other => panic!("expected modify, got {other:?}"),
    }
    let body = std::fs::read_to_string(dir.join(&id).join("SKILL.md")).unwrap();
    assert!(body.contains("缺经历就标缺口"));
    assert!(body.contains("## 功能子流程"));
    assert!(body.contains("## 原子坑点"));

    seed_read_task(&conn, "t3", "再来一次");
    let keep = r#"{"skip":false,"kind":"methodology","layer":"planning","action":"keep","target_id":"","name":"","description":"","when":"","principle":"","steps":[],"pitfalls":[],"dont":[]}"#;
    let cand3 = Candidate {
        task_ids: vec!["t3".into()],
        chain_key: "fs_read".into(),
        explicit: false,
        reason: AdmitReason::Model,
    };
    match extract_candidate(&conn, &dir, &cand3, &Scripted(keep.into())).unwrap() {
        ExtractStatus::Skipped(reason) => assert!(reason.contains("库内") || reason.contains("保留")),
        other => panic!("expected keep skip, got {other:?}"),
    }
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn history_skips_pending_and_consumed() {
    let conn = mem();
    seed_read_task(&conn, "queued", "阅读简历并生成面试题");
    seed_read_task(&conn, "used", "整理下载目录");
    seed_read_task(&conn, "hist", "把方案补成可落盘的文档");
    enqueue_candidate(&conn, "queued").unwrap();
    let mut st = load_state(&conn);
    st.consumed.push("used".into());
    save_state(&conn, &st).unwrap();
    let views = list_history_views(&conn, 40).unwrap();
    let ids: Vec<_> = views.iter().map(|v| v.task_id.as_str()).collect();
    assert_eq!(ids, vec!["hist"]);
    assert_eq!(views[0].reason, "模型提炼");
}
