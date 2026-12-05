//! MCP OAuth（plan-mcp-parity M4）：授权码 + PKCE、本机 token 存储、loopback 回调。
//!
//! ## 攻击面（AGENTS §1 / §9）
//! - 回调仅绑定 `127.0.0.1:17890–17899`，路径 `/mcp/oauth/callback`，短时单次 accept。
//! - 校验 OAuth `state`；强制 PKCE S256；token / client_secret 只落 `$APPDATA/mcp_oauth/`，
//!   不下发前端、不进 `headers_json`、不进可携带包。
//! - 系统浏览器打开授权 URL；不经 WebView 存 cookie。

pub mod browser;
pub mod callback;
pub mod cmds;
pub mod discovery;
pub mod flow;
pub mod pkce;
pub mod store;
pub mod token;

#[cfg(test)]
mod tests;

pub use cmds::{mcp_oauth_login, mcp_oauth_logout, mcp_oauth_set_secret, mcp_oauth_status};
pub use flow::token_for_connect;
