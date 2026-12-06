"use client";

// 已启用 MCP 只读展开列表。
import Link from "next/link";
import { useEffect, useState } from "react";
import { auditLink } from "@/components/agent/agentChrome";
import { ToolAccessRow } from "@/components/agent/ToolAccessRow";
import { CardHead } from "@/components/ui/CardHead";
import { mcpServerTools } from "@/lib/commands";
import { settingsHref } from "@/lib/settingsSections";
import type { McpServerRow, ToolDescriptor } from "@/lib/types";
import { cn } from "@/lib/cn";
import { hintLine } from "@/lib/uiText";

export interface McpAccessListProps {
  enabledMcp: McpServerRow[];
}

export function McpAccessList({ enabledMcp }: McpAccessListProps) {
  const [expanded, setExpanded] = useState<string | null>(null);
  const [mcpTools, setMcpTools] = useState<Record<string, ToolDescriptor[]>>({});
  const [toolsLoading, setToolsLoading] = useState(false);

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

  return (
    <div>
      <CardHead
        className="mb-2"
        title="已启用 MCP"
        action={<span className={hintLine}>{enabledMcp.length} 个服务</span>}
      />
      {enabledMcp.length === 0 ? (
        <p className={cn(hintLine, "m-0")} data-testid="mcp-access-empty">
          当前没有启用的 MCP。接入与启停在{" "}
          <Link href={settingsHref("mcp")} className={auditLink}>
            设置 · MCP
          </Link>
          。
        </p>
      ) : (
        <div className="flex flex-col gap-1" data-testid="mcp-access-list">
          {enabledMcp.map((s) => {
            const open = expanded === s.id;
            const tools = mcpTools[s.id];
            return (
              <div key={s.id} className="border-0">
                <button
                  type="button"
                  className="flex w-full min-w-0 cursor-pointer items-center gap-2 border-0 bg-transparent px-0 py-2 text-left font-[inherit] text-inherit"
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
                    className="pb-2 pl-4"
                    data-testid={`mcp-access-tools-${s.id}`}
                  >
                    {toolsLoading && !tools ? (
                      <p className={cn(hintLine, "m-0")}>加载工具清单…</p>
                    ) : !tools || tools.length === 0 ? (
                      <p className={cn(hintLine, "m-0")}>
                        暂无缓存工具；可在「MCP」里测试连接刷新。
                      </p>
                    ) : (
                      <ul className="m-0 flex list-none flex-col gap-1 border-0 pl-2.5">
                        {tools.map((t) => (
                          <ToolAccessRow
                            key={t.name}
                            name={t.name}
                            summary={t.summary}
                            access={t.access}
                            testId="mcp-access-tool"
                          />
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
  );
}
