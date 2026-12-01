//! OpenAI-compatible `/chat/completions` SSE frames (split from `cloud.rs`).

use super::LlmUsage;

/// One SSE data frame: optional text delta and/or trailing `usage`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct SseFrame {
    pub content: Option<String>,
    pub usage: Option<LlmUsage>,
}

/// Parse one SSE line of `/chat/completions` streaming.
/// `Ok(None)` = keepalive / comment / `[DONE]` / empty non-usage frame.
/// The error arm exists because providers report failures mid-stream as an
/// `error` object rather than an HTTP status.
pub fn parse_sse_frame(line: &str) -> Result<Option<SseFrame>, String> {
    let line = line.trim();
    if line.is_empty() || line.starts_with(':') {
        return Ok(None);
    }
    let Some(payload) = line.strip_prefix("data:") else {
        return Ok(None);
    };
    let payload = payload.trim();
    if payload == "[DONE]" {
        return Ok(None);
    }
    let value: serde_json::Value =
        serde_json::from_str(payload).map_err(|e| format!("bad sse line: {e}"))?;
    if let Some(err) = value.get("error") {
        let message = err
            .get("message")
            .and_then(|m| m.as_str())
            .unwrap_or("")
            .to_string();
        return Err(if message.is_empty() {
            "cloud error".into()
        } else {
            message
        });
    }
    let content = value
        .get("choices")
        .and_then(|c| c.get(0))
        .and_then(|c| c.get("delta"))
        .and_then(|d| d.get("content"))
        .and_then(|c| c.as_str())
        .filter(|c| !c.is_empty())
        .map(str::to_string);
    let usage = LlmUsage::from_value(&value);
    if content.is_none() && usage.is_none() {
        return Ok(None);
    }
    Ok(Some(SseFrame { content, usage }))
}

/// Content-only view（兼容旧测试 / 调用方）。
pub fn parse_sse_line(line: &str) -> Result<Option<String>, String> {
    Ok(parse_sse_frame(line)?.and_then(|f| f.content))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sse_line_parses_content_delta() {
        let line = r#"data: {"choices":[{"index":0,"delta":{"content":"你好"}}]}"#;
        assert_eq!(parse_sse_line(line).unwrap(), Some("你好".to_string()));
    }

    #[test]
    fn sse_line_stops_at_done() {
        assert_eq!(parse_sse_line("data: [DONE]").unwrap(), None);
    }

    #[test]
    fn sse_line_ignores_blank_and_comment_lines() {
        assert_eq!(parse_sse_line("").unwrap(), None);
        assert_eq!(parse_sse_line("   ").unwrap(), None);
        assert_eq!(parse_sse_line(": ping").unwrap(), None);
        assert_eq!(parse_sse_line("event: message").unwrap(), None);
    }

    #[test]
    fn sse_line_without_choices_is_none() {
        assert_eq!(
            parse_sse_line(r#"data: {"choices":[{"delta":{"role":"assistant"}}]}"#).unwrap(),
            None
        );
        assert_eq!(parse_sse_line(r#"data: {"choices":[]}"#).unwrap(), None);
        assert_eq!(
            parse_sse_line(r#"data: {"choices":[{"delta":{"content":""}}]}"#).unwrap(),
            None
        );
    }

    #[test]
    fn sse_frame_captures_usage_only_trailer() {
        let frame = parse_sse_frame(
            r#"data: {"choices":[],"usage":{"prompt_tokens":12,"completion_tokens":3}}"#,
        )
        .unwrap()
        .expect("usage frame");
        assert!(frame.content.is_none());
        let u = frame.usage.expect("usage");
        assert_eq!(u.prompt_tokens, Some(12));
        assert_eq!(u.completion_tokens, Some(3));
    }

    #[test]
    fn sse_line_surfaces_error_json() {
        let line =
            r#"data: {"error":{"message":"model not found","type":"invalid_request_error"}}"#;
        assert_eq!(
            parse_sse_line(line).unwrap_err(),
            "model not found".to_string()
        );
        assert_eq!(
            parse_sse_line(r#"data: {"error":{}}"#).unwrap_err(),
            "cloud error".to_string()
        );
    }

    #[test]
    fn sse_line_garbage_is_an_error_not_silence() {
        assert!(parse_sse_line("data: not-json").is_err());
    }
}
