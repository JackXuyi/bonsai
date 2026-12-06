// 工具档位只读行：徽标 + 工具名 + 摘要（内置 / MCP 共用）。
import { ToolAccessBadge } from "@/components/agent/ToolAccessBadge";
import { normalizeToolAccess } from "@/lib/toolAccess";

export interface ToolAccessRowProps {
  name: string;
  summary?: string | null;
  access?: string | null;
  /** 透传列表项测试 id */
  testId?: string;
}

export function ToolAccessRow({
  name,
  summary,
  access,
  testId = "builtin-access-row",
}: ToolAccessRowProps) {
  return (
    <li
      className="flex min-w-0 items-baseline gap-2 border-0 bg-transparent py-0.5"
      data-testid={testId}
    >
      <ToolAccessBadge access={normalizeToolAccess(access)} compact />
      <span className="shrink-0 font-mono text-sm text-ink">{name}</span>
      <span className="min-w-0 flex-1 truncate text-xs text-muted">
        {summary || "—"}
      </span>
    </li>
  );
}
