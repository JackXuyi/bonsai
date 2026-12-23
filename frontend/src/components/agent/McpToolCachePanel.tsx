"use client";

import { McpResourceSubtable } from "@/components/agent/McpResourceSubtable";
import { ToolAccessBadge } from "@/components/agent/ToolAccessBadge";
import { cn } from "@/lib/cn";
import type { ToolDescriptor } from "@/lib/types";
import { hintLine } from "@/lib/uiText";

export interface McpToolCachePanelProps {
  serverId: string;
  tools?: ToolDescriptor[];
  toolsLoading: boolean;
  resultTestId: string;
  toolsTestId: string;
  /** 卡片内限制高度并自滚；弹窗已有外层滚动时关掉，避免两层滚动条。 */
  containedScroll?: boolean;
}

/** 工具缓存 + 资源清单：卡片展开与编辑弹窗共用。 */
export function McpToolCachePanel({
  serverId,
  tools,
  toolsLoading,
  resultTestId,
  toolsTestId,
  containedScroll = true,
}: McpToolCachePanelProps) {
  return (
    <div
      className="min-w-0 overflow-hidden rounded-[8px] border border-solid border-line bg-bg px-2.5 py-2"
      data-testid={resultTestId}
    >
      <p className="m-0 mb-1.5 text-[11px] font-medium leading-none text-muted">
        工具{tools ? ` · ${tools.length}` : ""}
      </p>
      <div
        className={cn(
          "flex min-w-0 flex-col gap-2",
          containedScroll && "max-h-[240px] overflow-y-auto",
        )}
        data-testid={toolsTestId}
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
          <p className={hintLine}>工具缓存为空——打开编辑并测试连接后获取。</p>
        ) : null}
      </div>
      <McpResourceSubtable serverId={serverId} />
    </div>
  );
}
