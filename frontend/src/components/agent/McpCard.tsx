"use client";

// MCP 本机管理卡片：传输 / 状态 / 工具数，展开后列出缓存工具。
import { transportBadge } from "@/components/agent/agentChrome";
import {
  formatMcpCacheAt,
  mcpRowStatusLabel,
  mcpRowStatusTone,
} from "@/components/agent/mcpStatus";
import { McpOAuthControls } from "@/components/agent/McpOAuthControls";
import { McpResourceSubtable } from "@/components/agent/McpResourceSubtable";
import { ToolAccessBadge } from "@/components/agent/ToolAccessBadge";
import { Badge } from "@/components/ui/Badge";
import { Button } from "@/components/ui/Button";
import { IconButton } from "@/components/ui/IconButton";
import { cn } from "@/lib/cn";
import type { McpServerRow, ToolDescriptor } from "@/lib/types";
import { hintLine } from "@/lib/uiText";

export const MCP_CARD_GRID =
  "m-0 grid list-none grid-cols-1 items-start gap-3 p-0 min-[900px]:grid-cols-2 min-[1200px]:grid-cols-3";

const CARD =
  "flex h-full min-w-0 flex-col gap-2 rounded-[10px] border border-solid border-line bg-card px-3.5 py-3";

export interface McpCardProps {
  row: McpServerRow;
  highlight?: boolean;
  expanded: boolean;
  busy: boolean;
  tools?: ToolDescriptor[];
  toolsLoading: boolean;
  onToggleExpand: (id: string) => void;
  onTest: (id: string) => void;
  onToggle: (id: string, enable: boolean) => void;
  onEdit: (id: string) => void;
  onRemove: (id: string) => void;
  onChanged: () => void;
}

export function McpCard({
  row,
  highlight = false,
  expanded,
  busy,
  tools,
  toolsLoading,
  onToggleExpand,
  onTest,
  onToggle,
  onEdit,
  onRemove,
  onChanged,
}: McpCardProps) {
  const titleId = `mcp-card-${row.id}`;
  const canExpand = row.toolCount > 0;
  const cacheAt = formatMcpCacheAt(row.toolCacheAt);

  return (
    <article
      className={cn(
        CARD,
        highlight && "border-accent bg-accent-wash",
      )}
      data-testid="mcp-card"
      data-capability-id={row.id}
      data-highlight={highlight ? "1" : undefined}
      aria-labelledby={titleId}
    >
      <div className="flex items-start justify-between gap-2">
        <div className="flex min-w-0 flex-1 items-center gap-2">
          <span className={transportBadge} data-transport={row.transport}>
            {row.transport}
          </span>
          <h3
            id={titleId}
            className="m-0 min-w-0 overflow-hidden text-ellipsis whitespace-nowrap text-[13.5px] font-[650] leading-[1.35] tracking-[-0.01em] text-ink"
          >
            {canExpand ? (
              <button
                type="button"
                className="m-0 max-w-full cursor-pointer overflow-hidden text-ellipsis whitespace-nowrap border-0 bg-transparent p-0 text-left text-[13.5px] font-[650] leading-[1.35] tracking-[-0.01em] text-ink"
                aria-expanded={expanded}
                onClick={() => onToggleExpand(row.id)}
              >
                {row.name}
              </button>
            ) : (
              row.name
            )}
          </h3>
        </div>
        <Badge
          variant="status"
          tone={mcpRowStatusTone(row.status, row.enabled)}
          title={row.statusDetail ?? undefined}
          data-testid={`mcp-status-${row.id}`}
        >
          {mcpRowStatusLabel(row.status, row.enabled)}
        </Badge>
      </div>
      <p className="m-0 min-h-[1.45em] overflow-hidden text-ellipsis whitespace-nowrap text-[12px] leading-[1.45] text-muted">
        {row.toolCount > 0 ? `${row.toolCount} 工具` : "无工具"}
        {cacheAt ? ` · ${cacheAt}` : ""}
        {canExpand ? (expanded ? " · 收起工具" : " · 展开工具") : ""}
      </p>
      {row.transport === "http" || row.transport === "sse" ? (
        <McpOAuthControls row={row} onChanged={onChanged} />
      ) : null}
      <div className="mt-auto flex flex-wrap items-center justify-end gap-1.5">
        <IconButton
          label="测试"
          icon="flask"
          size="xs"
          loading={busy}
          onClick={() => onTest(row.id)}
        />
        <Button
          variant={row.enabled ? "danger" : "secondary"}
          size="xs"
          disabled={busy}
          onClick={() => onToggle(row.id, !row.enabled)}
        >
          {row.enabled ? "停用" : "启用"}
        </Button>
        <IconButton
          label="编辑"
          icon="edit"
          size="xs"
          onClick={() => onEdit(row.id)}
        />
        <IconButton
          label="删除"
          icon="trash"
          size="xs"
          onClick={() => onRemove(row.id)}
        />
      </div>
      {expanded && canExpand ? (
        <div
          className="min-w-0 overflow-hidden rounded-[8px] border border-solid border-line bg-bg px-2.5 py-2"
          data-testid={`mcp-result-${row.id}`}
        >
          <p className="m-0 mb-1.5 text-[11px] font-medium leading-none text-muted">
            工具{tools ? ` · ${tools.length}` : ""}
          </p>
          <div
            className="flex max-h-[240px] min-w-0 flex-col gap-2 overflow-y-auto"
            data-testid={`tools-of-${row.id}`}
          >
            {toolsLoading && !tools ? (
              <p className={hintLine}>拉取工具清单…</p>
            ) : null}
            {tools?.map((t) => (
              <div key={t.name} className="min-w-0">
                <div className="flex min-w-0 items-center gap-1.5">
                  <ToolAccessBadge access={t.access} compact />
                  <span
                    className="min-w-0 truncate font-mono text-[12px] leading-[1.35] text-ink"
                    title={t.name}
                  >
                    {t.name}
                  </span>
                </div>
                <p
                  className="m-0 mt-0.5 line-clamp-2 break-words text-[11.5px] leading-[1.4] text-muted"
                  title={t.summary || undefined}
                >
                  {t.summary || "—"}
                </p>
              </div>
            ))}
            {tools && tools.length === 0 ? (
              <p className={hintLine}>工具缓存为空——点「测试」重新连接获取。</p>
            ) : null}
          </div>
          <McpResourceSubtable serverId={row.id} />
        </div>
      ) : null}
    </article>
  );
}

export interface McpCardGridProps {
  rows: McpServerRow[];
  highlightId?: string | null;
  expandedId: string | null;
  busyId: string | null;
  tools: Record<string, ToolDescriptor[]>;
  toolsLoading: boolean;
  onToggleExpand: (id: string) => void;
  onTest: (id: string) => void;
  onToggle: (id: string, enable: boolean) => void;
  onEdit: (id: string) => void;
  onRemove: (id: string) => void;
  onChanged: () => void;
}

export function McpCardGrid({
  rows,
  highlightId,
  expandedId,
  busyId,
  tools,
  toolsLoading,
  onToggleExpand,
  onTest,
  onToggle,
  onEdit,
  onRemove,
  onChanged,
}: McpCardGridProps) {
  return (
    <ul className={MCP_CARD_GRID} role="list" data-testid="mcp-card-grid">
      {rows.map((row) => (
        <li key={row.id} className="min-w-0">
          <McpCard
            row={row}
            highlight={highlightId === row.id}
            expanded={expandedId === row.id}
            busy={busyId === row.id}
            tools={tools[row.id]}
            toolsLoading={toolsLoading}
            onToggleExpand={onToggleExpand}
            onTest={onTest}
            onToggle={onToggle}
            onEdit={onEdit}
            onRemove={onRemove}
            onChanged={onChanged}
          />
        </li>
      ))}
    </ul>
  );
}
