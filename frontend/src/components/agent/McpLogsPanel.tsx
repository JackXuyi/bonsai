"use client";

import { useCallback, useEffect, useState } from "react";
import { Badge } from "@/components/ui/Badge";
import { Button } from "@/components/ui/Button";
import { IconButton } from "@/components/ui/IconButton";
import { Dialog } from "@/components/ui/Dialog";
import { InlineAlert } from "@/components/ui/InlineAlert";
import { humanizeAgentError, mcpLogsClear, mcpLogsList } from "@/lib/commands";
import type { McpLogEntry } from "@/lib/types";
import { hintLine } from "@/lib/uiText";

function levelTone(level: string): "neutral" | "ok" | "warn" | "danger" | "accent" {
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

export interface McpLogsPanelProps {
  open: boolean;
  onClose: () => void;
  serverId?: string | null;
}

export function McpLogsPanel({ open, onClose, serverId = null }: McpLogsPanelProps) {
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
    if (open) void reload();
  }, [open, reload]);

  return (
    <Dialog
      open={open}
      onClose={onClose}
      title="MCP 日志"
      titleId="mcp-logs-title"
      description="内存环形缓冲（脱敏）；不含 Authorization / env 明文。"
      actions={
        <>
          <IconButton
            label="刷新"
            icon="refresh"
            loading={busy}
            onClick={() => void reload()}
          />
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
          <Button variant="primary" size="sm" onClick={onClose}>
            关闭
          </Button>
        </>
      }
    >
      <InlineAlert>{error}</InlineAlert>
      {rows.length === 0 ? (
        <p className={hintLine}>暂无日志。启停、测试或调用 MCP 后会出现。</p>
      ) : (
        <ul
          className="m-0 max-h-[320px] list-none overflow-auto p-0 font-mono text-xs leading-relaxed"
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
              <div className="whitespace-pre-wrap break-all text-ink">{r.message}</div>
            </li>
          ))}
        </ul>
      )}
    </Dialog>
  );
}
