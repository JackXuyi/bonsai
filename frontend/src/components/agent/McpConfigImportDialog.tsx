"use client";

import { useState } from "react";
import { Button } from "@/components/ui/Button";
import { Checkbox } from "@/components/ui/Checkbox";
import { Dialog } from "@/components/ui/Dialog";
import { InlineAlert } from "@/components/ui/InlineAlert";
import {
  humanizeAgentError,
  mcpConfigImport,
  mcpConfigPreview,
} from "@/lib/commands";
import type { DiscoveredServer } from "@/lib/types";
import { hintLine } from "@/lib/uiText";
import { transportBadge } from "@/components/agent/agentChrome";

export interface McpConfigImportDialogProps {
  open: boolean;
  onClose: () => void;
  onImported: () => void;
}

export function McpConfigImportDialog({
  open,
  onClose,
  onImported,
}: McpConfigImportDialogProps) {
  const [text, setText] = useState("");
  const [preview, setPreview] = useState<DiscoveredServer[] | null>(null);
  const [selected, setSelected] = useState<Set<string>>(new Set());
  const [error, setError] = useState<string | null>(null);
  const [msg, setMsg] = useState<string | null>(null);
  const [busy, setBusy] = useState(false);

  function reset() {
    setText("");
    setPreview(null);
    setSelected(new Set());
    setError(null);
    setMsg(null);
  }

  async function runPreview() {
    setBusy(true);
    setMsg(null);
    try {
      const rows = await mcpConfigPreview(text);
      setPreview(rows);
      setSelected(new Set(rows.filter((r) => !r.imported).map((r) => r.signature)));
      setError(null);
    } catch (e) {
      setError(humanizeAgentError(e));
    } finally {
      setBusy(false);
    }
  }

  async function runImport() {
    if (!preview || selected.size === 0) return;
    setBusy(true);
    try {
      const report = await mcpConfigImport(text, [...selected]);
      setMsg(
        `已导入 ${report.inserted} 条，跳过 ${report.skipped} 条。导入后默认停用。`,
      );
      setError(null);
      onImported();
      const rows = await mcpConfigPreview(text);
      setPreview(rows);
      setSelected(new Set(rows.filter((r) => !r.imported).map((r) => r.signature)));
    } catch (e) {
      setError(humanizeAgentError(e));
    } finally {
      setBusy(false);
    }
  }

  return (
    <Dialog
      open={open}
      onClose={() => {
        reset();
        onClose();
      }}
      title="导入 mcp.json"
      titleId="mcp-config-import-title"
      description="粘贴 Cursor / Claude 风格配置。密钥仅在本机解析；导入默认停用。"
      actions={
        <>
          <Button
            variant="ghost"
            size="sm"
            onClick={() => {
              reset();
              onClose();
            }}
          >
            关闭
          </Button>
          <Button
            variant="secondary"
            size="sm"
            loading={busy}
            disabled={!text.trim()}
            onClick={() => void runPreview()}
          >
            预览
          </Button>
          <Button
            variant="primary"
            size="sm"
            loading={busy}
            disabled={!preview || selected.size === 0}
            onClick={() => void runImport()}
          >
            导入选中
          </Button>
        </>
      }
    >
      <InlineAlert>{error}</InlineAlert>
      <InlineAlert tone="status">{msg}</InlineAlert>
      <textarea
        className="mb-2 box-border min-h-[120px] w-full resize-y appearance-none rounded-[6px] border border-solid border-line bg-card px-3 py-2 font-mono text-xs text-ink"
        placeholder='{ "mcpServers": { ... } }'
        value={text}
        onChange={(e) => setText(e.target.value)}
        aria-label="mcp.json 文本"
        data-testid="mcp-config-text"
      />
      {preview ? (
        preview.length === 0 ? (
          <p className={hintLine}>未解析到有效条目（需含 mcpServers 或 servers）。</p>
        ) : (
          <ul className="m-0 max-h-[220px] list-none overflow-auto p-0" data-testid="mcp-config-preview">
            {preview.map((r) => (
              <li
                key={r.signature}
                className="flex flex-wrap items-center gap-2 border-0 border-b border-solid border-line-soft py-1.5"
              >
                <Checkbox
                  disabled={r.imported}
                  checked={selected.has(r.signature)}
                  aria-label={`选择 ${r.name}`}
                  onCheckedChange={() => {
                    setSelected((prev) => {
                      const next = new Set(prev);
                      if (next.has(r.signature)) next.delete(r.signature);
                      else next.add(r.signature);
                      return next;
                    });
                  }}
                />
                <span className={transportBadge} data-transport={r.transport}>
                  {r.transport}
                </span>
                <span className="text-sm font-semibold text-ink">{r.name}</span>
                {r.imported ? (
                  <span className={hintLine}>已导入</span>
                ) : (
                  <span className={hintLine}>{r.command || r.url || ""}</span>
                )}
              </li>
            ))}
          </ul>
        )
      ) : (
        <p className={hintLine}>粘贴后点「预览」核对，再导入。</p>
      )}
    </Dialog>
  );
}
