//! Cloud multi-agent domain router (plan-perception-forced-edge P1).
//!
//! F1 协议：`route_domains` 特判轮（类 `submit_plan`）。Router **只产出域 + 补挂载**；
//! Force 执行仍走 [`super::cloud_forced::inject_recall_legs`]。默认关；本地永不调用。

use crate::memory::MemoryStore;

use super::cloud_util;
use super::trace::TraceRecorder;
use super::types::CHAT_TEMPERATURE;

/// settings：云端 Router 开关（默认关；值为 `"true"` 才开）。
pub(crate) const SETTING_CLOUD_MULTI_AGENT_ROUTER: &str = "cloud_multi_agent_router";

/// Router 可选域（与方案 JSON 对齐）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum RouteDomain {
    Recall,
    Perceive,
    Act,
}

pub(crate) fn force_wordtable_hit(user_text: &str) -> bool {
    crate::memory_search::might_recall(user_text)
        || crate::perception_search::might_perceive(user_text)
}

pub(crate) fn route_domains_spec() -> crate::llm::ToolSpec {
    crate::llm::ToolSpec {
        name: "route_domains".into(),
        description: "选择本轮需要的能力域。仅在路由轮调用一次；domains 取 recall / perceive / act 子集。"
            .into(),
        parameters: Some(serde_json::json!({
            "type": "object",
            "properties": {
                "domains": {
                    "type": "array",
                    "description": "能力域列表；空或含 none 表示不补挂 Force 域",
                    "items": {
                        "type": "string",
                        "enum": ["recall", "perceive", "act", "none"]
                    }
                },
                "reason": {
                    "type": "string",
                    "description": "仅供审计，不向用户展示"
                }
            },
            "required": ["domains"]
        })),
        retain: true,
    }
}

/// 解析 `route_domains` 参数；非法形状 → None（降级）。
pub(crate) fn parse_routed_domains(args: &serde_json::Value) -> Option<Vec<RouteDomain>> {
    let raw = args.get("domains")?.as_array()?;
    let mut out = Vec::new();
    for v in raw {
        let s = v.as_str()?.trim();
        match s {
            "recall" => out.push(RouteDomain::Recall),
            "perceive" => out.push(RouteDomain::Perceive),
            "act" => out.push(RouteDomain::Act),
            "none" | "" => {}
            _ => return None,
        }
    }
    // 去重保序
    let mut seen = [false; 3];
    out.retain(|d| {
        let i = match d {
            RouteDomain::Recall => 0,
            RouteDomain::Perceive => 1,
            RouteDomain::Act => 2,
        };
        if seen[i] {
            false
        } else {
            seen[i] = true;
            true
        }
    });
    Some(out)
}

fn kit_has_tool(kit: &crate::mcp_admin::AgentKit, name: &str) -> bool {
    kit.catalog_all().iter().any(|d| d.name == name)
}

/// 按 Router 结果补挂 Force 域 Provider（act 不代调、通常 no-op）。
pub(crate) fn mount_force_domains(
    kit: &mut crate::mcp_admin::AgentKit,
    domains: &[RouteDomain],
) -> Vec<&'static str> {
    let mut mounted = Vec::new();
    for d in domains {
        match d {
            RouteDomain::Recall if !kit_has_tool(kit, "memory_search") => {
                kit.providers
                    .push(Box::new(crate::memory_search::MemorySearchProvider));
                mounted.push("memory_search");
            }
            RouteDomain::Perceive if !kit_has_tool(kit, "perception_search") => {
                kit.providers
                    .push(Box::new(crate::perception_search::PerceptionSearchProvider));
                mounted.push("perception_search");
            }
            RouteDomain::Recall | RouteDomain::Perceive | RouteDomain::Act => {}
        }
    }
    mounted
}

fn domain_label(d: RouteDomain) -> &'static str {
    match d {
        RouteDomain::Recall => "recall",
        RouteDomain::Perceive => "perceive",
        RouteDomain::Act => "act",
    }
}

/// 可选 Router 轮：设置关 / 词表已命中 → 跳过；失败不阻断。
/// 成功时可能改 `kit.providers`；调用方须在之后重算工具目录再 `inject_recall_legs`。
pub(crate) fn maybe_run_router(
    store: &MemoryStore,
    client: &dyn crate::llm::ChatClient,
    kit: &mut crate::mcp_admin::AgentKit,
    msgs: &mut Vec<crate::llm::ToolMsg>,
    user_text: &str,
    rec: &mut TraceRecorder,
    requests: &mut usize,
) {
    if !cloud_util::setting_flag_true(store, SETTING_CLOUD_MULTI_AGENT_ROUTER) {
        return;
    }
    if force_wordtable_hit(user_text) {
        kit.trace("cloud:router:skip-wordtable".into());
        rec.simple(
            "router_domains",
            "Router 跳过（词表已命中）",
            "skipped",
            None,
        );
        return;
    }

    let t0 = std::time::Instant::now();
    let mut route_msgs = msgs.clone();
    route_msgs.push(crate::llm::ToolMsg::user(
        "（系统指令：请只调用 route_domains 选择本轮需要的能力域（recall=记忆检索，perceive=感知检索，act=行动工具目录）。不要调用其它工具；若无需检索可返回空 domains。）",
    ));
    let specs = vec![route_domains_spec()];
    let mut no_stats: Option<&mut dyn FnMut(serde_json::Value)> = None;
    let out = super::llm_call::invoke_tools(
        client,
        &route_msgs,
        &specs,
        CHAT_TEMPERATURE,
        crate::llm::CHAT_TIMEOUT_SECS,
        rec,
        &mut no_stats,
        None,
    );
    *requests += 1;
    let prompt_log = serde_json::to_string(&route_msgs).unwrap_or_default();

    match out {
        Ok(pr) => {
            let call = pr.tool_calls.iter().find(|c| c.name == "route_domains");
            match call.and_then(|c| parse_routed_domains(&c.arguments)) {
                Some(domains) => {
                    let mounted = mount_force_domains(kit, &domains);
                    let labels: Vec<&str> = domains.iter().copied().map(domain_label).collect();
                    let joined = if labels.is_empty() {
                        "none".to_string()
                    } else {
                        labels.join(",")
                    };
                    let reason = call
                        .and_then(|c| c.arguments.get("reason"))
                        .and_then(|v| v.as_str())
                        .unwrap_or("");
                    let summary = format!(
                        "domains={joined} mounted={} reason={}",
                        mounted.join(","),
                        crate::agent_tools::clip_chars(reason, 80)
                    );
                    // 协议回执接入 msgs（对齐 submit_plan），便于后续 FC 看见路由结果。
                    if let Some(c) = call {
                        let id = if c.id.is_empty() {
                            format!("router-{}", *requests)
                        } else {
                            c.id.clone()
                        };
                        msgs.push(crate::llm::ToolMsg::assistant_tool_calls(vec![
                            crate::llm::ToolCallOut {
                                id: id.clone(),
                                name: "route_domains".into(),
                                arguments: c.arguments.to_string(),
                            },
                        ]));
                        msgs.push(crate::llm::ToolMsg::tool_result(
                            &id,
                            &format!("已选择域：{joined}"),
                        ));
                    }
                    kit.trace(format!("cloud:router:{joined}"));
                    rec.router_round(&prompt_log, &summary, "ok", t0.elapsed());
                }
                None => {
                    kit.trace("cloud:router:degraded".into());
                    rec.router_round(&prompt_log, "", "degraded", t0.elapsed());
                }
            }
        }
        Err(e) => {
            kit.trace("cloud:router:error".into());
            let f = crate::failure::Failure::from_llm(&e);
            rec.router_round(
                &prompt_log,
                &format!(
                    "kind={} attempts={} {}",
                    f.kind.as_str(),
                    f.attempts,
                    f.detail
                ),
                "error",
                t0.elapsed(),
            );
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parse_routed_domains_dedupes_and_ignores_none() {
        let args = serde_json::json!({
            "domains": ["perceive", "none", "perceive", "act", "recall"],
            "reason": "模糊问句"
        });
        let d = parse_routed_domains(&args).expect("ok");
        assert_eq!(
            d,
            vec![
                RouteDomain::Perceive,
                RouteDomain::Act,
                RouteDomain::Recall
            ]
        );
    }

    #[test]
    fn parse_routed_domains_rejects_unknown() {
        let args = serde_json::json!({ "domains": ["voice"] });
        assert!(parse_routed_domains(&args).is_none());
    }

    #[test]
    fn force_wordtable_hit_true_on_literal_perception() {
        assert!(force_wordtable_hit("调用 perception_search 查昨日事件"));
    }

    #[test]
    fn force_wordtable_hit_false_on_greeting() {
        assert!(!force_wordtable_hit("你好"));
    }
}
