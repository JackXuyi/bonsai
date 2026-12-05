//! MCP resources / prompts 查询面（plan-mcp-parity M3）。
//! 与对话挂载的 `mcp_proto` 工具分离：此处供设置 / Composer 面板管理命令使用。

use serde::{Deserialize, Serialize};

use crate::mcp::{McpClient, CALL_TIMEOUT, ERR_TIMEOUT, ERR_UNREACHABLE};

/// 面板 / 设置子表一行资源。
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct McpResourceItem {
    pub uri: String,
    pub name: String,
    pub description: Option<String>,
    pub mime_type: Option<String>,
}

/// 提示模板元数据（含参数 schema 摘要）。
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct McpPromptItem {
    pub name: String,
    pub title: Option<String>,
    pub description: Option<String>,
    pub arguments: Vec<McpPromptArg>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct McpPromptArg {
    pub name: String,
    pub title: Option<String>,
    pub description: Option<String>,
    pub required: bool,
}

/// 引用到对话的预览（截断 + untrusted 帽）。
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct McpResourceQuote {
    pub uri: String,
    pub text: String,
    pub truncated: bool,
}

/// prompts/get 渲染结果，供插入 Composer。
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct McpPromptRender {
    pub name: String,
    pub text: String,
}

const QUOTE_MAX: usize = 4000;

impl McpClient {
    pub fn list_resource_items(&self) -> Result<Vec<McpResourceItem>, String> {
        let listed = tauri::async_runtime::block_on(async {
            tokio::time::timeout(CALL_TIMEOUT, self.service.list_all_resources()).await
        })
        .map_err(|_| ERR_TIMEOUT.to_string())?
        .map_err(|e| format!("{ERR_UNREACHABLE}: {e}"))?;
        Ok(listed
            .into_iter()
            .map(|r| McpResourceItem {
                uri: r.uri,
                name: r.name,
                description: r.description,
                mime_type: r.mime_type,
            })
            .collect())
    }

    pub fn list_prompt_items(&self) -> Result<Vec<McpPromptItem>, String> {
        let listed = tauri::async_runtime::block_on(async {
            tokio::time::timeout(CALL_TIMEOUT, self.service.list_all_prompts()).await
        })
        .map_err(|_| ERR_TIMEOUT.to_string())?
        .map_err(|e| format!("{ERR_UNREACHABLE}: {e}"))?;
        Ok(listed
            .into_iter()
            .map(|p| McpPromptItem {
                name: p.name,
                title: p.title,
                description: p.description,
                arguments: p
                    .arguments
                    .unwrap_or_default()
                    .into_iter()
                    .map(|a| McpPromptArg {
                        name: a.name,
                        title: a.title,
                        description: a.description,
                        required: a.required.unwrap_or(false),
                    })
                    .collect(),
            })
            .collect())
    }

    pub fn quote_resource(&self, uri: &str) -> Result<McpResourceQuote, String> {
        let full = self.read_resource_text(uri)?;
        let truncated = full.chars().count() > QUOTE_MAX;
        let body: String = full.chars().take(QUOTE_MAX).collect();
        let text = format!(
            "【untrusted：MCP 资源引用 {uri}】\n{body}{}",
            if truncated { "\n…（已截断）" } else { "" }
        );
        Ok(McpResourceQuote {
            uri: uri.to_string(),
            text,
            truncated,
        })
    }

    pub fn render_prompt(
        &self,
        name: &str,
        args: Option<serde_json::Map<String, serde_json::Value>>,
    ) -> Result<McpPromptRender, String> {
        let mut params = rmcp::model::GetPromptRequestParams::new(name.to_string());
        if let Some(a) = args {
            params = params.with_arguments(a);
        }
        let result = tauri::async_runtime::block_on(async {
            tokio::time::timeout(CALL_TIMEOUT, self.service.get_prompt(params)).await
        })
        .map_err(|_| ERR_TIMEOUT.to_string())?
        .map_err(|e| format!("{ERR_UNREACHABLE}: {e}"))?;
        Ok(McpPromptRender {
            name: name.to_string(),
            text: prompt_result_to_text(&result),
        })
    }

    /// 连接成功后写入 prompt 缓存（短 TTL 由读取方判定）。
    pub fn prompt_cache_json(&self) -> Result<String, String> {
        let items = self.list_prompt_items()?;
        serde_json::to_string(&items).map_err(|e| e.to_string())
    }
}

fn prompt_result_to_text(result: &rmcp::model::GetPromptResult) -> String {
    let mut out = String::new();
    if let Some(d) = &result.description {
        if !d.trim().is_empty() {
            out.push_str(d.trim());
            out.push('\n');
        }
    }
    for m in &result.messages {
        let role = match m.role {
            rmcp::model::Role::User => "user",
            rmcp::model::Role::Assistant => "assistant",
        };
        if let Some(t) = m.content.as_text() {
            out.push_str(&format!("[{role}] {}\n", t.text.trim()));
        }
    }
    out.trim().to_string()
}

pub fn prompt_cache_key(server_id: &str) -> String {
    format!("mcp.prompt_cache.{server_id}")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn prompt_text_joins_roles() {
        let result = rmcp::model::GetPromptResult::new(vec![
            rmcp::model::PromptMessage::new_text(rmcp::model::Role::User, "你好"),
            rmcp::model::PromptMessage::new_text(rmcp::model::Role::Assistant, "嗨"),
        ])
        .with_description("demo");
        let text = prompt_result_to_text(&result);
        assert!(text.contains("demo"));
        assert!(text.contains("[user] 你好"));
        assert!(text.contains("[assistant] 嗨"));
    }
}
