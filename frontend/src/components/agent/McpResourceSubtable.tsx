"use client";

import { useEffect, useState } from "react";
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
    return <p className={hintLine}>{error}</p>;
  }
  if (!items) {
    return <p className={hintLine}>拉取资源清单…</p>;
  }
  if (items.length === 0) {
    return <p className={hintLine}>此服务器未声明资源。</p>;
  }

  return (
    <div
      className="mt-1 grid grid-cols-1 gap-x-5 gap-y-0.5 border-0 border-t border-dashed border-line pt-1.5"
      data-testid={`resources-of-${serverId}`}
    >
      <p className={`${hintLine} col-span-full mb-0.5`}>资源</p>
      {items.map((r) => (
        <div key={r.uri} className="flex min-w-0 items-baseline gap-2">
          <span className="shrink-0 font-mono text-sm">{r.name}</span>
          <span className="min-w-0 overflow-hidden text-ellipsis whitespace-nowrap font-mono text-xs text-muted">
            {r.uri}
          </span>
        </div>
      ))}
    </div>
  );
}
