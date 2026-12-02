//! plan-memory-layers M4：X=24 / digest=1200 与本地 NUM_CTX 共存回归。

use crate::llm::ollama::NUM_CTX;
use crate::persona::eval::Turn;

use super::{
    build, BuildInput, Budget, CAP_DIGEST, DIGEST_MAX_CHARS, KEEP_RAW_TURNS, MIN_KEEP_TURNS,
    SOFT_BUDGET_DEFAULT,
};

fn turn(user: &str, assistant: &str) -> Turn {
    Turn {
        user: user.into(),
        assistant: assistant.into(),
    }
}

#[test]
fn m4_constants_match_plan_context_v1() {
    assert_eq!(KEEP_RAW_TURNS, 24, "X 与 HISTORY_MAX_TURNS / plan-context v1");
    assert_eq!(CAP_DIGEST, 1200, "digest 段 token 上限");
    assert_eq!(DIGEST_MAX_CHARS, 1200, "digest 落库字符上限与 CAP 对齐");
    assert_eq!(NUM_CTX, 8192, "本地窗口未放宽");
}

#[test]
fn local_num_ctx_still_trims_below_keep_raw_of_24() {
    // X=24 不得硬塞满本地 8192：长轮仍由 C0 裁到远小于 KEEP_RAW。
    let long = "很长的内容".repeat(50);
    let history: Vec<Turn> = (0..KEEP_RAW_TURNS)
        .map(|i| turn(&format!("{i}{long}"), &format!("答{i}{long}")))
        .collect();
    let budget = Budget::new(NUM_CTX, SOFT_BUDGET_DEFAULT);
    let built = build(
        BuildInput {
            env: "",
            body: "你是盆栽。",
            digest: None,
            retrieved: None,
            prior_tools: &[],
            history,
            user_text: "继续",
            reserve_tool_room: false,
        },
        budget,
    );
    assert!(built.dropped > 0, "本地小窗必须丢轮");
    assert!(
        built.turns.len() < KEEP_RAW_TURNS,
        "不得因 X=24 塞满本地窗口：kept={}",
        built.turns.len()
    );
    assert!(built.turns.len() >= MIN_KEEP_TURNS);
}
