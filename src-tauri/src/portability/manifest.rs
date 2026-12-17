//! Manifest + settings allowlist / secret denylist.

use serde::{Deserialize, Serialize};

pub const PORTABILITY_VERSION: u32 = 1;
/// 接受的 SQLite user_version 下界（Reliability Phase 1 起较稳）。
pub const DB_SCHEMA_MIN: i64 = 18;

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PortabilityManifest {
    pub portability_version: u32,
    pub db_schema: i64,
    pub db_schema_min: i64,
    pub db_schema_max: i64,
    pub exported_at: String,
    pub includes: ManifestIncludes,
    pub secrets_policy: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ManifestIncludes {
    pub relationship_scores: bool,
    pub persona_name: bool,
    pub perception: bool,
}

/// 可导出的 settings 键（白名单；密钥永不在此）。
pub const SETTINGS_ALLOWLIST: &[&str] = &[
    "llm_provider",
    "llm_local_model",
    "llm_active_id",
    "llm_routing_mode",
    "approval_mode",
    "predict_lm_enabled",
    "proactive_frequency",
    "ui:session_stats",
    "skill_enabled",
    "loop_autorestart",
    "ctx_digest_model",
    "onboarding_done",
    "age_group",
    "cloud_multi_agent_router",
    "tools.web.enabled",
    "tools.web.search_provider",
    "tools.web.deepseek.base_url",
    // Personal Agent S4：换机后连接器偏好跟走（非密钥）
    "tools.mail.enabled",
    "tools.mail.send",
    "tools.calendar.enabled",
    "tools.calendar.remind",
    "tools.calendar.write",
];

/// 导出/导入时必须剔除的 settings 键。
pub const SECRET_SETTING_KEYS: &[&str] = &[
    "llm_cloud_entries",
    "tools.web.deepseek.api_key",
];
