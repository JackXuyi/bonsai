"use client";

import { useState } from "react";
import { Button } from "@/components/ui/Button";
import { Input } from "@/components/ui/Input";
import { humanizeAgentError, mcpPromptGet } from "@/lib/commands";
import type { McpPromptItem, McpProtocolServer } from "@/lib/types";
import { hintLine } from "@/lib/uiText";
import { cn } from "@/lib/cn";
import {
  skillSlashDesc,
  skillSlashEmpty,
  skillSlashItem,
  skillSlashName,
} from "./composerClasses";

export interface McpPanelPromptsProps {
  rows: McpProtocolServer[];
  onInsert: (text: string) => void;
  onClose: () => void;
}

export function McpPanelPrompts({
  rows,
  onInsert,
  onClose,
}: McpPanelPromptsProps) {
  const [picked, setPicked] = useState<{
    serverId: string;
    serverName: string;
    prompt: McpPromptItem;
  } | null>(null);
  const [args, setArgs] = useState<Record<string, string>>({});
  const [busy, setBusy] = useState(false);
  const [error, setError] = useState<string | null>(null);

  const withPrompts = rows.filter((r) => r.prompts.length > 0);

  if (picked) {
    return (
      <div className="px-2 py-1.5" data-testid="mcp-prompt-form">
        <div className="mb-2 flex items-center justify-between gap-2">
          <span className="text-xs font-semibold text-ink">
            {picked.serverName} / {picked.prompt.title || picked.prompt.name}
          </span>
          <Button
            variant="ghost"
            size="xs"
            onClick={() => {
              setPicked(null);
              setArgs({});
              setError(null);
            }}
          >
            返回
          </Button>
        </div>
        {picked.prompt.description ? (
          <p className={`${hintLine} mb-2`}>{picked.prompt.description}</p>
        ) : null}
        {picked.prompt.arguments.map((a) => (
          <label key={a.name} className="mb-1.5 block">
            <span className="mb-0.5 block text-xs text-muted">
              {a.title || a.name}
              {a.required ? " *" : ""}
            </span>
            <Input
              size="sm"
              value={args[a.name] ?? ""}
              placeholder={a.description || a.name}
              onChange={(e) =>
                setArgs((prev) => ({ ...prev, [a.name]: e.target.value }))
              }
            />
          </label>
        ))}
        {error ? <p className={`${hintLine} text-danger`}>{error}</p> : null}
        <Button
          variant="secondary"
          size="sm"
          className="mt-1"
          loading={busy}
          onClick={() => {
            void (async () => {
              setBusy(true);
              setError(null);
              try {
                const rendered = await mcpPromptGet(
                  picked.serverId,
                  picked.prompt.name,
                  args,
                );
                onInsert(rendered.text || `（空提示：${picked.prompt.name}）`);
                onClose();
              } catch (e) {
                setError(humanizeAgentError(e));
              } finally {
                setBusy(false);
              }
            })();
          }}
        >
          插入到输入框
        </Button>
      </div>
    );
  }

  if (withPrompts.length === 0) {
    return (
      <div className={skillSlashEmpty}>已启用的 MCP 暂无提示模板。</div>
    );
  }

  return (
    <div className="max-h-[280px] overflow-auto">
      {withPrompts.map((s) => (
        <div key={s.id} className="border-0 border-b border-solid border-line-soft px-2 py-1.5">
          <div className="mb-1 text-xs font-semibold text-ink">{s.name}</div>
          <ul className="m-0 list-none p-0">
            {s.prompts.map((p) => (
              <li key={p.name}>
                <button
                  type="button"
                  className={skillSlashItem(false)}
                  title={p.description || p.name}
                  disabled={!s.connected}
                  onClick={() => {
                    setPicked({
                      serverId: s.id,
                      serverName: s.name,
                      prompt: p,
                    });
                    setArgs({});
                    setError(null);
                  }}
                >
                  <span className={cn(skillSlashName, "font-mono")}>
                    {p.title || p.name}
                  </span>
                  {p.description ? (
                    <span className={skillSlashDesc}>{p.description}</span>
                  ) : null}
                </button>
              </li>
            ))}
          </ul>
        </div>
      ))}
      <p className={`${hintLine} m-0 px-2 pt-1`}>
        选模板可填参数后插入 Composer；不改人设权威源。
      </p>
    </div>
  );
}
