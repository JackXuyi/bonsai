"use client";

import { useEffect, useState } from "react";
import { InlineAlert } from "@/components/ui/InlineAlert";
import { humanizeAgentError, mcpServerResources } from "@/lib/commands";
import type { McpResourceItem } from "@/lib/types";
import { hintLine } from "@/lib/uiText";

export interface McpResourceSubtableProps {
  serverId: string;
}

/** 设置行展开区：只读资源子表。 */
export function McpResourceSubtable({ serverId }: McpResourceSubtableProps) {
  const [items, setItems] = useState<McpResourceItem[] | null>(null);
  const [error, setError] = useState<string | null>(null);

  useEffect(() => {
    let cancelled = false;
    setItems(null);
    setError(null);
    mcpServerResources(serverId)
      .then((list) => {
        if (!cancelled) setItems(list);
      })
      .catch((e) => {
        if (!cancelled) setError(humanizeAgentError(e));
      });
    return () => {
      cancelled = true;
    };
  }, [serverId]);

  if (error) {
    return (
      <InlineAlert className="mt-2 break-words px-2 py-1.5 text-[11px]">
        {error}
      </InlineAlert>
    );
  }
  if (!items) {
    return <p className={`${hintLine} mt-2`}>拉取资源清单…</p>;
  }
  if (items.length === 0) {
    return <p className={`${hintLine} mt-2`}>此服务器未声明资源。</p>;
  }

  return (
    <div
      className="mt-2 flex min-w-0 flex-col gap-1.5 border-0 border-t border-dashed border-line pt-1.5"
      data-testid={`resources-of-${serverId}`}
    >
      <p className={`${hintLine} m-0`}>资源</p>
      {items.map((r) => (
        <div key={r.uri} className="min-w-0">
          <span
            className="block truncate font-mono text-[12px] leading-[1.35] text-ink"
            title={r.name}
          >
            {r.name}
          </span>
          <span
            className="block truncate font-mono text-[11px] leading-[1.35] text-muted"
            title={r.uri}
          >
            {r.uri}
          </span>
        </div>
      ))}
    </div>
  );
}
