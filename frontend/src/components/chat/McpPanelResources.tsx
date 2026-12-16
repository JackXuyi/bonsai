"use client";

import { useState } from "react";
import { Button } from "@/components/ui/Button";
import { humanizeAgentError, mcpResourceQuote } from "@/lib/commands";
import type { McpProtocolServer } from "@/lib/types";
import { hintLine } from "@/lib/uiText";
import { cn } from "@/lib/cn";
import {
  skillSlashDesc,
  skillSlashEmpty,
  skillSlashItem,
  skillSlashName,
} from "./composerClasses";

export interface McpPanelResourcesProps {
  rows: McpProtocolServer[];
  onInsert: (text: string) => void;
  onClose: () => void;
}

export function McpPanelResources({
  rows,
  onInsert,
  onClose,
}: McpPanelResourcesProps) {
  const [busy, setBusy] = useState<string | null>(null);
  const [error, setError] = useState<string | null>(null);

  const withResources = rows.filter((r) => r.resources.length > 0);
  if (withResources.length === 0) {
    return (
      <div className={skillSlashEmpty}>已启用的 MCP 暂无资源可浏览。</div>
    );
  }

  async function quote(serverId: string, uri: string) {
    setBusy(`${serverId}:${uri}`);
    setError(null);
    try {
      const q = await mcpResourceQuote(serverId, uri);
      onInsert(q.text);
      onClose();
    } catch (e) {
      setError(humanizeAgentError(e));
    } finally {
      setBusy(null);
    }
  }

  return (
    <div className="max-h-[280px] overflow-auto">
      {error ? <p className={`${hintLine} px-2 text-danger`}>{error}</p> : null}
      {withResources.map((s) => (
        <div key={s.id} className="border-0 border-b border-solid border-line-soft px-2 py-1.5">
          <div className="mb-1 text-xs font-semibold text-ink">{s.name}</div>
          <ul className="m-0 list-none p-0">
            {s.resources.map((r) => (
              <li key={r.uri} className="flex items-start gap-1 py-0.5">
                <button
                  type="button"
                  className={cn(skillSlashItem(false), "min-w-0 flex-1")}
                  title={r.description || r.uri}
                  disabled={!!busy}
                  onClick={() => {
                    onInsert(`请读取 MCP 资源 ${s.name} / ${r.uri} `);
                    onClose();
                  }}
                >
                  <span className={cn(skillSlashName, "font-mono")}>{r.name}</span>
                  <span className={cn(skillSlashDesc, "font-mono")}>{r.uri}</span>
                </button>
                <Button
                  variant="ghost"
                  size="xs"
                  loading={busy === `${s.id}:${r.uri}`}
                  disabled={!s.connected || !!busy}
                  title={s.connected ? "读入摘要到对话" : "未连接，无法读取"}
                  onClick={() => void quote(s.id, r.uri)}
                >
                  引用
                </Button>
              </li>
            ))}
          </ul>
        </div>
      ))}
      <p className={`${hintLine} m-0 px-2 pt-1`}>
        点击名称插入「请读取」提示；「引用」会读入截断摘要（标 untrusted）。
      </p>
    </div>
  );
}
