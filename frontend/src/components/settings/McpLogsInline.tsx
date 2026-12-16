"use client";

// MCP 日志内嵌列表（设置 L3 logs tab；Dialog 版仍见 McpLogsPanel）。
import { useCallback, useEffect, useState } from "react";
import { Badge } from "@/components/ui/Badge";
import { Button } from "@/components/ui/Button";
import { InlineAlert } from "@/components/ui/InlineAlert";
import { humanizeAgentError, mcpLogsClear, mcpLogsList } from "@/lib/commands";
import type { McpLogEntry } from "@/lib/types";
import { hintLine } from "@/lib/uiText";

function levelTone(
  level: string
): "neutral" | "ok" | "warn" | "danger" | "accent" {
  switch (level) {
    case "error":
      return "danger";
    case "warn":
      return "warn";
    case "info":
      return "accent";
    default:
      return "neutral";
  }
}

export function McpLogsInline({ serverId = null }: { serverId?: string | null }) {
  const [rows, setRows] = useState<McpLogEntry[]>([]);
  const [error, setError] = useState<string | null>(null);
  const [busy, setBusy] = useState(false);

  const reload = useCallback(async () => {
    setBusy(true);
    try {
      setRows(await mcpLogsList(serverId, 200));
      setError(null);
    } catch (e) {
      setError(humanizeAgentError(e));
    } finally {
      setBusy(false);
    }
  }, [serverId]);

  useEffect(() => {
    void reload();
  }, [reload]);

  return (
    <div className="flex flex-col gap-2" data-testid="mcp-logs-inline">
      <div className="flex flex-wrap gap-1.5">
        <Button
          variant="ghost"
          size="sm"
          loading={busy}
          onClick={() => void reload()}
        >
          刷新
        </Button>
        <Button
          variant="secondary"
          size="sm"
          onClick={async () => {
            try {
              await mcpLogsClear();
              await reload();
            } catch (e) {
              setError(humanizeAgentError(e));
            }
          }}
        >
          清空
        </Button>
      </div>
      <p className={hintLine}>
        内存环形缓冲（脱敏）；不含 Authorization / env 明文。
      </p>
      <InlineAlert>{error}</InlineAlert>
      {rows.length === 0 ? (
        <p className={hintLine}>暂无日志。启停、测试或调用 MCP 后会出现。</p>
      ) : (
        <ul
          className="m-0 list-none p-0 font-mono text-xs leading-relaxed"
          data-testid="mcp-logs-list"
        >
          {rows.map((r) => (
            <li
              key={r.id}
              className="border-0 border-b border-solid border-line-soft py-1.5 last:border-b-0"
            >
              <div className="mb-0.5 flex flex-wrap items-center gap-1.5">
                <span className="text-faint">{r.at.slice(11, 19)}</span>
                <Badge variant="status" tone={levelTone(r.level)}>
                  {r.level}
                </Badge>
                <span className="text-accent-ink">{r.kind}</span>
                {r.serverName ? (
                  <span className="text-muted">· {r.serverName}</span>
                ) : null}
              </div>
              <div className="whitespace-pre-wrap break-all text-ink">
                {r.message}
              </div>
            </li>
          ))}
        </ul>
      )}
    </div>
  );
}
