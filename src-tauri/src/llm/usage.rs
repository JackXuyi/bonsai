//! Provider token / cache usage (plan-session-stats P1 · plan-context T7).

use serde_json::Value;

/// Disjoint token buckets from a provider `usage` object.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct LlmUsage {
    pub prompt_tokens: Option<i64>,
    pub completion_tokens: Option<i64>,
    pub cache_read_tokens: Option<i64>,
    pub cache_write_tokens: Option<i64>,
}

impl LlmUsage {
    pub fn is_empty(&self) -> bool {
        self.prompt_tokens.is_none()
            && self.completion_tokens.is_none()
            && self.cache_read_tokens.is_none()
            && self.cache_write_tokens.is_none()
    }

    /// Merge another report (Σ across tool-loop HTTP requests).
    pub fn merge(&mut self, other: &Self) {
        self.prompt_tokens = sum_opt(self.prompt_tokens, other.prompt_tokens);
        self.completion_tokens = sum_opt(self.completion_tokens, other.completion_tokens);
        self.cache_read_tokens = sum_opt(self.cache_read_tokens, other.cache_read_tokens);
        self.cache_write_tokens = sum_opt(self.cache_write_tokens, other.cache_write_tokens);
    }

    /// Parse OpenAI-compatible / DeepSeek `usage` (+ optional prompt cache details).
    pub fn from_value(v: &Value) -> Option<Self> {
        let usage = v.get("usage")?;
        if usage.is_null() {
            return None;
        }
        let prompt = int_field(usage, "prompt_tokens");
        let completion = int_field(usage, "completion_tokens")
            .or_else(|| int_field(usage, "output_tokens"));
        let mut cache_read = int_field(usage, "prompt_cache_hit_tokens")
            .or_else(|| int_field(usage, "cache_read_input_tokens"));
        let mut cache_write = int_field(usage, "prompt_cache_miss_tokens")
            .or_else(|| int_field(usage, "cache_creation_input_tokens"));
        if let Some(details) = usage.get("prompt_tokens_details") {
            cache_read = cache_read.or_else(|| int_field(details, "cached_tokens"));
            cache_write = cache_write.or_else(|| int_field(details, "cache_write_tokens"));
        }
        let out = Self {
            prompt_tokens: prompt,
            completion_tokens: completion,
            cache_read_tokens: cache_read,
            cache_write_tokens: cache_write,
        };
        if out.is_empty() {
            None
        } else {
            Some(out)
        }
    }
}

fn int_field(v: &Value, key: &str) -> Option<i64> {
    v.get(key).and_then(|x| {
        x.as_i64()
            .or_else(|| x.as_u64().map(|u| u as i64))
            .or_else(|| x.as_f64().map(|f| f as i64))
    })
}

fn sum_opt(a: Option<i64>, b: Option<i64>) -> Option<i64> {
    match (a, b) {
        (None, None) => None,
        (Some(x), None) | (None, Some(x)) => Some(x),
        (Some(x), Some(y)) => Some(x.saturating_add(y)),
    }
}

/// Streaming chat outcome (text + optional trailing usage frame).
#[derive(Debug, Clone, Default)]
pub struct StreamOutcome {
    pub text: String,
    pub usage: Option<LlmUsage>,
}

impl From<String> for StreamOutcome {
    fn from(text: String) -> Self {
        Self { text, usage: None }
    }
}

/// Shortest decode window that may contribute to session TPS (plan §3.1).
pub const DECODE_MIN_MS: i64 = 200;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_basic_and_cache_details() {
        let v = serde_json::json!({
            "usage": {
                "prompt_tokens": 100,
                "completion_tokens": 20,
                "prompt_tokens_details": { "cached_tokens": 80 }
            }
        });
        let u = LlmUsage::from_value(&v).unwrap();
        assert_eq!(u.prompt_tokens, Some(100));
        assert_eq!(u.completion_tokens, Some(20));
        assert_eq!(u.cache_read_tokens, Some(80));
    }

    #[test]
    fn merge_sums_buckets() {
        let mut a = LlmUsage {
            prompt_tokens: Some(10),
            completion_tokens: Some(2),
            cache_read_tokens: None,
            cache_write_tokens: Some(1),
        };
        a.merge(&LlmUsage {
            prompt_tokens: Some(5),
            completion_tokens: None,
            cache_read_tokens: Some(3),
            cache_write_tokens: Some(1),
        });
        assert_eq!(a.prompt_tokens, Some(15));
        assert_eq!(a.completion_tokens, Some(2));
        assert_eq!(a.cache_read_tokens, Some(3));
        assert_eq!(a.cache_write_tokens, Some(2));
    }
}
