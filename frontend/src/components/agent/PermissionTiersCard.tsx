"use client";

// 权限分级卡（roadmap P4-2 / G-10）：三档说明 + 全局 Ask 策略 + 内置/MCP 档位一览。
// 档位权威在 Rust ToolDescriptor.access，本卡只展示，不可改写。
import Link from "next/link";
import { useCallback, useEffect, useState } from "react";
import { auditLink } from "@/components/agent/agentChrome";
import { ApprovalModeRow } from "@/components/agent/ApprovalModeRow";
import {
  AgentList,
  AgentName,
  AgentRow,
  AgentRowMain,
} from "@/components/agent/AgentRow";
import { BudgetCapsRow } from "@/components/agent/BudgetCapsRow";
import { RouterModeRow } from "@/components/agent/RouterModeRow";
import { ToolAccessBadge } from "@/components/agent/ToolAccessBadge";
import { InlineAlert } from "@/components/ui/InlineAlert";
import { Select } from "@/components/ui/Select";
import {
  builtinToolsList,
  humanizeAgentError,
  mcpServerList,
  mcpServerTools,
  sessionSetPreset,
} from "@/lib/commands";
import { settingsHref } from "@/lib/settingsSections";
import { presetChoices } from "@/lib/sessionPolicy";
import { useSessionStore } from "@/lib/stores/sessionStore";
import {
  TOOL_ACCESS_HINT,
  TOOL_ACCESS_LABEL,
  TOOL_ACCESS_ORDER,
  normalizeToolAccess,
} from "@/lib/toolAccess";
import type { McpServerRow, ToolDescriptor } from "@/lib/types";
import { cn } from "@/lib/cn";
import { cardTitle, hintLine } from "@/lib/uiText";

export function PermissionTiersCard() {
  const [builtins, setBuiltins] = useState<ToolDescriptor[]>([]);
  const [mcpRows, setMcpRows] = useState<McpServerRow[]>([]);
  const [expanded, setExpanded] = useState<string | null>(null);
  const [mcpTools, setMcpTools] = useState<Record<string, ToolDescriptor[]>>({});
  const [toolsLoading, setToolsLoading] = useState(false);
  const [error, setError] = useState<string | null>(null);
  const sessionId = useSessionStore((s) => s.currentId);
  const sessions = useSessionStore((s) => s.list);
  const loadSessions = useSessionStore((s) => s.load);
  const preset = sessions.find((s) => s.id === sessionId)?.toolPreset || "standard";

  const refreshMcp = useCallback(async () => {
    try {
      setMcpRows(await mcpServerList());
    } catch (e) {
      setMcpRows([]);
      setError(humanizeAgentError(e));
    }
  }, []);

  useEffect(() => {
    void builtinToolsList()
      .then(setBuiltins)
      .catch((e) => {
        setBuiltins([]);
        setError(humanizeAgentError(e));
      });
    void refreshMcp();
  }, [refreshMcp]);

  useEffect(() => {
    if (!expanded || mcpTools[expanded] || toolsLoading) return;
    setToolsLoading(true);
    mcpServerTools(expanded)
      .then((list) => {
        const sorted = [...list].sort((a, b) => a.name.localeCompare(b.name));
        setMcpTools((prev) => ({ ...prev, [expanded]: sorted }));
      })
      .catch(() => setMcpTools((prev) => ({ ...prev, [expanded]: [] })))
      .finally(() => setToolsLoading(false));
  }, [expanded, mcpTools, toolsLoading]);

  const enabledMcp = mcpRows.filter((r) => r.enabled);

  return (
    <div className="card" data-testid="permission-tiers-card">
      <p className={cardTitle}>工具权限分级</p>
      <p className={hintLine}>
        每个工具固定一档：只读直行、写操作每次询问、危险操作禁止。档位由引擎声明，不能在此改写。
      </p>
      <label className="row">
        <span className="row-label">本会话工具预设</span>
        <Select
          size="sm"
          aria-label="本会话工具预设"
          value={preset === "read_only" ? "read_only" : "standard"}
          onChange={(e) => {
            const next = e.target.value === "read_only" ? "read_only" : "standard";
            void sessionSetPreset(sessionId, next)
              .then(() => loadSessions())
              .catch((err) => setError(humanizeAgentError(err)));
          }}
          options={presetChoices().map((choice) => ({
            value: choice.id,
            label: choice.label,
          }))}
        />
      </label>
      <p className={hintLine}>
        与对话输入框「问 / 想 / 做」同步：只读≈问，标准≈做。细粒度计划模式请用输入框切换。
      </p>

      <div className="my-2 flex flex-col gap-1" data-testid="access-tier-legend">
        {TOOL_ACCESS_ORDER.map((tier) => (
          <div key={tier} className="flex items-center gap-2">
            <ToolAccessBadge access={tier} />
            <span className={hintLine}>
              {TOOL_ACCESS_LABEL[tier]} · {TOOL_ACCESS_HINT[tier]}
            </span>
          </div>
        ))}
      </div>

      <InlineAlert>{error}</InlineAlert>
      <ApprovalModeRow onError={setError} />
      <BudgetCapsRow onError={setError} />
      <RouterModeRow onError={setError} />

      <div className="mt-2.5 flex items-center justify-between">
        <p className="m-0 text-md font-semibold text-ink">内置工具档位</p>
        <span className={hintLine}>{builtins.length} 个 · 随版本内置</span>
      </div>
      {builtins.length === 0 ? (
        <p className={cn(hintLine, "mt-2")}>没有内置工具。</p>
      ) : (
        <AgentList>
          {builtins.map((t) => {
            const access = normalizeToolAccess(t.access);
            return (
              <AgentRow key={t.name} data-testid="builtin-access-row">
                <AgentRowMain>
                  <ToolAccessBadge access={access} />
                  <AgentName className="font-mono">{t.name}</AgentName>
                  <span className={hintLine}>{t.summary}</span>
                </AgentRowMain>
              </AgentRow>
            );
          })}
        </AgentList>
      )}

      <div className="mt-2.5 flex items-center justify-between">
        <p className="m-0 text-md font-semibold text-ink">已启用 MCP 工具档位</p>
        <span className={hintLine}>{enabledMcp.length} 个服务</span>
      </div>
      {enabledMcp.length === 0 ? (
        <p className={cn(hintLine, "mt-2")} data-testid="mcp-access-empty">
          当前没有启用的 MCP。接入与启停在{" "}
          <Link href={settingsHref("mcp")} className={auditLink}>
            设置 · MCP
          </Link>
          。
        </p>
      ) : (
        <AgentList data-testid="mcp-access-list">
          {enabledMcp.map((s) => {
            const open = expanded === s.id;
            const tools = mcpTools[s.id];
            return (
              <div key={s.id}>
                <button
                  type="button"
                  className="flex w-full min-w-0 cursor-pointer flex-col gap-1 overflow-hidden rounded-sm border border-line bg-transparent px-2.5 py-2 text-left font-[inherit] text-inherit"
                  data-testid="mcp-access-server"
                  aria-expanded={open}
                  onClick={() => setExpanded(open ? null : s.id)}
                >
                  <AgentRowMain>
                    <AgentName>{s.name}</AgentName>
                    <span className={hintLine}>
                      {s.toolCount} 个工具 · 默认只读
                    </span>
                  </AgentRowMain>
                </button>
                {open && (
                  <div
                    className="mb-1.5 ml-2.5 break-all whitespace-pre-wrap border-l-2 border-line px-2.5 py-1.5 text-sm"
                    data-testid={`mcp-access-tools-${s.id}`}
                  >
                    {toolsLoading && !tools ? (
                      <p className={hintLine}>加载工具清单…</p>
                    ) : !tools || tools.length === 0 ? (
                      <p className={hintLine}>暂无缓存工具；可在「MCP」里测试连接刷新。</p>
                    ) : (
                      tools.map((t) => (
                        <AgentRow key={t.name} data-testid="mcp-access-tool">
                          <AgentRowMain>
                            <ToolAccessBadge access={normalizeToolAccess(t.access)} />
                            <AgentName className="font-mono">{t.name}</AgentName>
                            <span className={hintLine}>{t.summary}</span>
                          </AgentRowMain>
                        </AgentRow>
                      ))
                    )}
                  </div>
                )}
              </div>
            );
          })}
        </AgentList>
      )}

      <p className={cn(hintLine, "mt-2")}>
        MCP 工具默认「只读」；写类若未声明更高档，仍受上方「只读工具确认」约束。完整调用留痕见{" "}
        <Link href={settingsHref("audit")} className={auditLink}>
          设置 · 工具审计
        </Link>
        。
      </p>
    </div>
  );
}
