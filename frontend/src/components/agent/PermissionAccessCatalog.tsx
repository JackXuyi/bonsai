"use client";

// 工具档位一览（只读）：内置分组 + 搜索筛选；已启用 MCP 可展开。
import Link from "next/link";
import { useCallback, useEffect, useMemo, useState } from "react";
import { auditLink } from "@/components/agent/agentChrome";
import { ToolAccessBadge } from "@/components/agent/ToolAccessBadge";
import { InlineAlert } from "@/components/ui/InlineAlert";
import { Input } from "@/components/ui/Input";
import { Segmented } from "@/components/ui/Segmented";
import {
  builtinToolsList,
  humanizeAgentError,
  mcpServerList,
  mcpServerTools,
} from "@/lib/commands";
import { settingsHref } from "@/lib/settingsSections";
import {
  BUILTIN_GROUP_LABEL,
  BUILTIN_GROUP_ORDER,
  builtinToolGroup,
  normalizeToolAccess,
  type BuiltinToolGroupId,
  type ToolAccess,
} from "@/lib/toolAccess";
import type { McpServerRow, ToolDescriptor } from "@/lib/types";
import { cn } from "@/lib/cn";
import { hintLine } from "@/lib/uiText";

type AccessFilter = "all" | ToolAccess;

export function PermissionAccessCatalog() {
  const [builtins, setBuiltins] = useState<ToolDescriptor[]>([]);
  const [mcpRows, setMcpRows] = useState<McpServerRow[]>([]);
  const [expanded, setExpanded] = useState<string | null>(null);
  const [mcpTools, setMcpTools] = useState<Record<string, ToolDescriptor[]>>({});
  const [toolsLoading, setToolsLoading] = useState(false);
  const [error, setError] = useState<string | null>(null);
  const [query, setQuery] = useState("");
  const [accessFilter, setAccessFilter] = useState<AccessFilter>("all");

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

  const filteredBuiltins = useMemo(() => {
    const q = query.trim().toLowerCase();
    return builtins.filter((t) => {
      const access = normalizeToolAccess(t.access);
      if (accessFilter !== "all" && access !== accessFilter) return false;
      if (!q) return true;
      return (
        t.name.toLowerCase().includes(q) ||
        (t.summary || "").toLowerCase().includes(q)
      );
    });
  }, [builtins, query, accessFilter]);

  const grouped = useMemo(() => {
    const map = new Map<BuiltinToolGroupId, ToolDescriptor[]>();
    for (const id of BUILTIN_GROUP_ORDER) map.set(id, []);
    for (const t of filteredBuiltins) {
      const g = builtinToolGroup(t.name);
      map.get(g)!.push(t);
    }
    return BUILTIN_GROUP_ORDER.map((id) => ({
      id,
      label: BUILTIN_GROUP_LABEL[id],
      tools: map.get(id) ?? [],
    })).filter((g) => g.tools.length > 0);
  }, [filteredBuiltins]);

  return (
    <div
      className="flex flex-col gap-4 px-4 py-3"
      data-testid="permission-access-catalog"
    >
      <InlineAlert>{error}</InlineAlert>

      <div>
        <div className="mb-2 flex flex-wrap items-center justify-between gap-2">
          <p className="m-0 text-sm font-semibold text-ink">内置工具</p>
          <span className={hintLine}>
            {filteredBuiltins.length}
            {filteredBuiltins.length !== builtins.length
              ? ` / ${builtins.length}`
              : ""}{" "}
            个 · 随版本内置
          </span>
        </div>
        <div className="mb-2 flex flex-wrap items-center gap-2">
          <Input
            size="sm"
            className="min-w-[140px] flex-1"
            placeholder="搜索工具名 / 说明"
            value={query}
            onChange={(e) => setQuery(e.target.value)}
            data-testid="builtin-access-search"
            aria-label="搜索内置工具"
          />
          <Segmented
            size="sm"
            aria-label="按档位筛选"
            value={accessFilter}
            onChange={setAccessFilter}
            options={[
              { value: "all", label: "全部" },
              { value: "read", label: "只读" },
              { value: "ask", label: "询问" },
              { value: "forbidden", label: "禁止" },
            ]}
          />
        </div>

        {builtins.length === 0 ? (
          <p className={cn(hintLine, "m-0")}>没有内置工具。</p>
        ) : filteredBuiltins.length === 0 ? (
          <p className={cn(hintLine, "m-0")}>没有匹配的工具。</p>
        ) : (
          <div className="overflow-hidden rounded-[6px] border border-solid border-line">
            {grouped.map((g) => (
              <div key={g.id}>
                <p className="m-0 border-b border-solid border-line-soft bg-bg-sunk px-3 py-1.5 text-[11px] font-medium tracking-wide text-muted">
                  {g.label}
                  <span className="ml-1.5 font-normal text-faint">
                    {g.tools.length}
                  </span>
                </p>
                <ul className="m-0 list-none p-0">
                  {g.tools.map((t) => {
                    const access = normalizeToolAccess(t.access);
                    return (
                      <li
                        key={t.name}
                        className="flex min-w-0 items-baseline gap-2 border-b border-solid border-line-soft px-3 py-2 last:border-b-0"
                        data-testid="builtin-access-row"
                      >
                        <ToolAccessBadge access={access} compact />
                        <span className="shrink-0 font-mono text-sm text-ink">
                          {t.name}
                        </span>
                        <span className="min-w-0 flex-1 truncate text-xs text-muted">
                          {t.summary || "—"}
                        </span>
                      </li>
                    );
                  })}
                </ul>
              </div>
            ))}
          </div>
        )}
      </div>

      <div>
        <div className="mb-2 flex flex-wrap items-center justify-between gap-2">
          <p className="m-0 text-sm font-semibold text-ink">已启用 MCP</p>
          <span className={hintLine}>{enabledMcp.length} 个服务</span>
        </div>
        {enabledMcp.length === 0 ? (
          <p className={cn(hintLine, "m-0")} data-testid="mcp-access-empty">
            当前没有启用的 MCP。接入与启停在{" "}
            <Link href={settingsHref("mcp")} className={auditLink}>
              设置 · MCP
            </Link>
            。
          </p>
        ) : (
          <div
            className="overflow-hidden rounded-[6px] border border-solid border-line"
            data-testid="mcp-access-list"
          >
            {enabledMcp.map((s, idx) => {
              const open = expanded === s.id;
              const tools = mcpTools[s.id];
              return (
                <div
                  key={s.id}
                  className={cn(
                    idx > 0 && "border-t border-solid border-line-soft",
                  )}
                >
                  <button
                    type="button"
                    className="flex w-full min-w-0 cursor-pointer items-center gap-2 border-0 bg-transparent px-3 py-2.5 text-left font-[inherit] text-inherit hover:bg-[color-mix(in_srgb,var(--ink)_3%,transparent)]"
                    data-testid="mcp-access-server"
                    aria-expanded={open}
                    onClick={() => setExpanded(open ? null : s.id)}
                  >
                    <span className="select-none text-faint" aria-hidden>
                      {open ? "▾" : "▸"}
                    </span>
                    <span className="min-w-0 flex-1 truncate text-sm font-medium text-ink">
                      {s.name}
                    </span>
                    <span className={hintLine}>
                      {s.toolCount} 工具 · 默认只读
                    </span>
                  </button>
                  {open ? (
                    <div
                      className="border-t border-solid border-line-soft bg-[color-mix(in_srgb,var(--bg)_55%,var(--card))] px-3 py-2"
                      data-testid={`mcp-access-tools-${s.id}`}
                    >
                      {toolsLoading && !tools ? (
                        <p className={cn(hintLine, "m-0")}>加载工具清单…</p>
                      ) : !tools || tools.length === 0 ? (
                        <p className={cn(hintLine, "m-0")}>
                          暂无缓存工具；可在「MCP」里测试连接刷新。
                        </p>
                      ) : (
                        <ul className="m-0 list-none border-l-2 border-solid border-line pl-2.5">
                          {tools.map((t) => (
                            <li
                              key={t.name}
                              className="flex min-w-0 items-baseline gap-2 py-1"
                              data-testid="mcp-access-tool"
                            >
                              <ToolAccessBadge
                                access={normalizeToolAccess(t.access)}
                                compact
                              />
                              <span className="shrink-0 font-mono text-sm text-ink">
                                {t.name}
                              </span>
                              <span className="min-w-0 flex-1 truncate text-xs text-muted">
                                {t.summary || "—"}
                              </span>
                            </li>
                          ))}
                        </ul>
                      )}
                    </div>
                  ) : null}
                </div>
              );
            })}
          </div>
        )}
      </div>

      <p className={cn(hintLine, "m-0")}>
        MCP 工具默认「只读」；写类若未声明更高档，仍受「只读工具确认」约束。完整调用留痕见{" "}
        <Link href={settingsHref("audit")} className={auditLink}>
          设置 · 工具审计
        </Link>
        。
      </p>
    </div>
  );
}
