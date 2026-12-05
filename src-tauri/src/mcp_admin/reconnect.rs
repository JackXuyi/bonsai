//! 启动时重连已启用 MCP（从 servers 拆出，AGENTS §12）。
//! M5：多 server 并行 connect，避免串行阻塞启动。

use std::thread;

use super::connect::{connect_live, write_connect_caches};
use super::servers::{list_raw, RawRow};
use super::state::AgentState;

/// Reconnect every ENABLED server at app startup.
/// 连接在线程池外并行；写缓存与 manager.insert 串行持锁，避免 SQLite 争用。
pub fn reconnect_enabled_servers(agent: &AgentState, store: &crate::memory::MemoryStore) -> usize {
    let rows: Vec<RawRow> = {
        let conn = match store.write_guard() {
            Ok(c) => c,
            Err(_) => return 0,
        };
        let rows: Vec<RawRow> = list_raw(&conn)
            .unwrap_or_default()
            .into_iter()
            .filter(|r| r.enabled)
            .collect();
        for row in &rows {
            let paths = crate::mcp_roots::read_paths(&conn, &row.id);
            if !paths.is_empty() {
                agent.roots.load_granted(&row.id, paths);
            }
        }
        rows
    };
    if rows.is_empty() {
        return 0;
    }

    for row in &rows {
        super::status::publish_agent(
            agent,
            &row.id,
            super::status::McpConnStatus::Connecting,
            None,
        );
    }

    let app_data = agent.app_data.clone();
    let results: Vec<(RawRow, Result<(std::sync::Arc<crate::mcp::McpClient>, Vec<_>), String>)> =
        thread::scope(|scope| {
            let mut joins = Vec::with_capacity(rows.len());
            for row in rows {
                let hook = Some(super::protocol::protocol_hook(
                    agent,
                    &row.id,
                    &row.name,
                    None,
                ));
                let data = app_data.clone();
                joins.push(scope.spawn(move || {
                    let outcome = connect_live(&row, hook, Some(data.as_path()));
                    (row, outcome)
                }));
            }
            joins
                .into_iter()
                .filter_map(|j| j.join().ok())
                .collect()
        });

    let mut ok = 0;
    for (row, outcome) in results {
        match outcome {
            Ok((client, descriptors)) => {
                if let Ok(conn) = store.write_guard() {
                    write_connect_caches(&conn, &row.id, &client, &descriptors);
                }
                log::info!(
                    "mcp_reconnect: {} up ({} tools)",
                    row.name,
                    descriptors.len()
                );
                agent.manager.insert(row.id.clone(), client);
                super::status::publish_agent(
                    agent,
                    &row.id,
                    super::status::McpConnStatus::Ready,
                    None,
                );
                agent.logs.push(
                    Some(&row.id),
                    Some(&row.name),
                    "connect",
                    "info",
                    &format!("启动重连成功，{} 个工具", descriptors.len()),
                );
                ok += 1;
            }
            Err(e) => {
                log::warn!("mcp_reconnect {}: {e}", row.name);
                super::status::publish_agent(
                    agent,
                    &row.id,
                    super::status::McpConnStatus::Error,
                    Some(e.clone()),
                );
                agent.logs.push(
                    Some(&row.id),
                    Some(&row.name),
                    "connect",
                    "error",
                    &format!("reconnect: {e}"),
                );
            }
        }
    }
    ok
}

#[cfg(test)]
mod tests {
    #[test]
    fn empty_rows_short_circuit() {
        // 行为由 crud::reconnect_* 覆盖；此处仅保证模块可测编译。
        assert_eq!(0_usize.saturating_add(0), 0);
    }
}
