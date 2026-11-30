//! W2-T5 / plan-predict G5：本地模型猜一句；失败回落 RulePredictor。

use std::sync::Arc;

use serde::Deserialize;

use crate::llm::{self, ChatClient, Msg, TaskLeg};
use crate::memory::db;

use super::{Basis, PredictionCandidate, PredictionDigest, PredictionGenerator, RulePredictor};

/// Settings：为 "0" / "false" / "off" 时关掉 LM 腿（默认开，D7 内测）。
pub const SETTING_PREDICT_LM: &str = "predict_lm_enabled";

const LM_TIMEOUT_SECS: u64 = 20;

const SYSTEM: &str = r#"你是桌面搭子的「每日一猜」模块。根据用户习惯与应用节奏，猜一句他接下来可能要做什么。
规则：
- guess 必须是一句完整中文（可带一点俏皮），像搭子说话，不要列表。
- ask_after_hour 是 0–23 的本地钟点。
- 只能引用输入里给出的 preference_id 或 event_id 作为依据；没有依据就不要猜。
- confidence 在 0.3–0.85。
- 宁缺毋滥：没把握就不要硬猜。"#;

#[derive(Debug, Deserialize)]
struct LmGuess {
    guess: String,
    ask_after_hour: u32,
    #[serde(default)]
    preference_id: Option<i64>,
    #[serde(default)]
    event_id: Option<i64>,
    #[serde(default)]
    confidence: Option<f64>,
}

pub fn lm_enabled(conn: &rusqlite::Connection) -> bool {
    match db::get_setting(conn, SETTING_PREDICT_LM) {
        Ok(Some(v)) => {
            let t = v.trim().to_ascii_lowercase();
            !(t == "0" || t == "false" || t == "off" || t == "no")
        }
        // 缺省：开（D7）；读失败当关，避免误打模型。
        Ok(None) => true,
        Err(_) => false,
    }
}

pub fn prediction_guess_schema() -> serde_json::Value {
    serde_json::json!({
        "type": "object",
        "properties": {
            "guess": { "type": "string" },
            "ask_after_hour": { "type": "integer", "minimum": 0, "maximum": 23 },
            "preference_id": { "type": ["integer", "null"] },
            "event_id": { "type": ["integer", "null"] },
            "confidence": { "type": "number" }
        },
        "required": ["guess", "ask_after_hour"]
    })
}

fn digest_prompt(digest: &PredictionDigest) -> String {
    let mut out = String::from("【习惯】\n");
    if digest.habits.is_empty() {
        out.push_str("（无）\n");
    } else {
        for (id, content, conf) in digest.habits.iter().take(5) {
            out.push_str(&format!("- preference_id={id} conf={conf:.2}: {content}\n"));
        }
    }
    out.push_str("\n【节奏】\n");
    if digest.rhythm.is_empty() {
        out.push_str("（无）\n");
    } else {
        for e in digest.rhythm.iter().take(8) {
            out.push_str(&format!(
                "- app={} hour={} days={} sample_event_id={}\n",
                e.app, e.hour, e.days, e.sample_event_id
            ));
        }
    }
    out.push_str("\n【昨日最早 app】\n");
    if digest.yesterday_apps.is_empty() {
        out.push_str("（无）\n");
    } else {
        for (app, hour, eid) in digest.yesterday_apps.iter().take(5) {
            out.push_str(&format!("- app={app} hour={hour} event_id={eid}\n"));
        }
    }
    out.push_str("\n请输出一条猜测 JSON。");
    out
}

pub struct LocalLmPredictor {
    pub client: Arc<dyn ChatClient>,
}

impl LocalLmPredictor {
    pub fn new() -> Self {
        Self {
            client: llm::client_for(TaskLeg::Background),
        }
    }

    fn via_llm(&self, digest: &PredictionDigest) -> Option<PredictionCandidate> {
        let reply = self
            .client
            .chat_structured(
                &[
                    Msg::system(SYSTEM),
                    Msg::user(digest_prompt(digest)),
                ],
                &prediction_guess_schema(),
                0.4,
                LM_TIMEOUT_SECS,
            )
            .ok()?;
        parse_lm_guess(&reply, digest)
    }
}

impl Default for LocalLmPredictor {
    fn default() -> Self {
        Self::new()
    }
}

impl PredictionGenerator for LocalLmPredictor {
    fn predict(&self, digest: &PredictionDigest) -> Option<PredictionCandidate> {
        self.via_llm(digest)
    }
}

fn parse_lm_guess(raw: &str, digest: &PredictionDigest) -> Option<PredictionCandidate> {
    let t = raw.trim().trim_start_matches("```json").trim_start_matches("```").trim_end_matches("```").trim();
    let g: LmGuess = serde_json::from_str(t).ok()?;
    let guess = g.guess.trim().to_string();
    if guess.is_empty() || guess.chars().count() > 120 {
        return None;
    }
    if g.ask_after_hour > 23 {
        return None;
    }
    let mut basis = Vec::new();
    if let Some(id) = g.preference_id {
        if digest.habits.iter().any(|(hid, _, _)| *hid == id) {
            basis.push(Basis::Preference { id });
        }
    }
    if let Some(id) = g.event_id {
        let ok = digest.rhythm.iter().any(|e| e.sample_event_id == id)
            || digest.yesterday_apps.iter().any(|(_, _, eid)| *eid == id);
        if ok {
            basis.push(Basis::Event { id });
        }
    }
    if basis.is_empty() {
        return None;
    }
    let confidence = g.confidence.unwrap_or(0.55).clamp(0.3, 0.85);
    Some(PredictionCandidate {
        guess,
        basis,
        ask_after_hour: g.ask_after_hour,
        confidence,
    })
}

/// LM 优先；失败或关闭 → RulePredictor。
pub fn predict_with_fallback(
    conn: &rusqlite::Connection,
    digest: &PredictionDigest,
) -> Option<PredictionCandidate> {
    if lm_enabled(conn) {
        if let Some(c) = LocalLmPredictor::new().predict(digest) {
            return Some(c);
        }
    }
    RulePredictor.predict(digest)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::llm::{LlmError, Msg as LlmMsg};

    struct OkClient(&'static str);
    impl ChatClient for OkClient {
        fn chat(&self, _: &[LlmMsg], _: f64, _: u64) -> Result<String, LlmError> {
            Err(LlmError::Decode("unused".into()))
        }
        fn chat_stream(
            &self,
            _: &[LlmMsg],
            _: f64,
            _: u64,
            _: &mut dyn FnMut(&str),
        ) -> Result<crate::llm::StreamOutcome, LlmError> {
            Err(LlmError::Decode("unused".into()))
        }
        fn is_up(&self) -> bool {
            true
        }
        fn chat_structured(
            &self,
            _: &[LlmMsg],
            _: &serde_json::Value,
            _: f64,
            _: u64,
        ) -> Result<String, LlmError> {
            Ok(self.0.into())
        }
    }

    #[test]
    fn parses_valid_guess_with_habit_basis() {
        let digest = PredictionDigest {
            habits: vec![(7, "用户 14 点左右开会".into(), 0.8)],
            ..PredictionDigest::default()
        };
        let raw = r#"{"guess":"我猜你接下来大概要开会——猜错了别笑我。","ask_after_hour":14,"preference_id":7,"confidence":0.7}"#;
        let c = parse_lm_guess(raw, &digest).unwrap();
        assert!(c.guess.contains("开会"));
        assert_eq!(c.ask_after_hour, 14);
        assert!(matches!(c.basis[0], Basis::Preference { id: 7 }));
    }

    #[test]
    fn rejects_guess_without_valid_basis() {
        let digest = PredictionDigest::default();
        let raw = r#"{"guess":"随便猜","ask_after_hour":10,"preference_id":99}"#;
        assert!(parse_lm_guess(raw, &digest).is_none());
    }

    #[test]
    fn local_predictor_uses_injected_client() {
        let digest = PredictionDigest {
            habits: vec![(1, "用户喜欢午休".into(), 0.6)],
            ..PredictionDigest::default()
        };
        let p = LocalLmPredictor {
            client: Arc::new(OkClient(
                r#"{"guess":"午休时间到了？","ask_after_hour":12,"preference_id":1,"confidence":0.6}"#,
            )),
        };
        let c = p.predict(&digest).unwrap();
        assert!(c.guess.contains("午休"));
    }
}
