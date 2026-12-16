"use client";

import { useCallback, useEffect, useMemo, useState } from "react";
import { ToolAccessBadge } from "@/components/agent/ToolAccessBadge";
import { transportBadge } from "@/components/agent/agentChrome";
import { McpPanelPrompts } from "@/components/chat/McpPanelPrompts";
import { McpPanelResources } from "@/components/chat/McpPanelResources";
import { Button } from "@/components/ui/Button";
import { Input } from "@/components/ui/Input";
import { Segmented } from "@/components/ui/Segmented";
import { VirtualList } from "@/components/ui/VirtualList";
import { MCP_VIRTUALIZE_THRESHOLD } from "@/lib/virtualWindow";
import {
  humanizeAgentError,
  mcpEnabledCatalog,
  mcpProtocolCatalog,
} from "@/lib/commands";
import type { McpEnabledServer, McpProtocolServer } from "@/lib/types";
import { settingsCapabilityHref } from "@/lib/settingsSections";
import { useLlmStore } from "@/lib/stores/llmStore";
import { readLocalFlag, writeLocalFlag } from "@/lib/uiPersist";
import { hintLine } from "@/lib/uiText";
import { useRouter } from "next/navigation";
import { cn } from "@/lib/cn";
import {
  skillSlashDesc,
  skillSlashEmpty,
  skillSlashItem,
  skillSlashMenu,
  skillSlashName,
} from "./composerClasses";

export interface McpToolsPanelProps {
  open: boolean;
  onClose: () => void;
  /** 插入提示到输入框 */
  onInsert: (text: string) => void;
}

type Tab = "tools" | "resources" | "prompts";

const FOLD_PREFIX = "bonsai.mcp.panel.fold.";
const MOUNTED_ONLY_KEY = "bonsai.mcp.panel.mountedOnly";

export function McpToolsPanel({ open, onClose, onInsert }: McpToolsPanelProps) {
  const provider = useLlmStore((s) => s.provider);
  const isCloud = provider === "cloud";
  const router = useRouter();
  const [tab, setTab] = useState<Tab>("tools");
  const [toolRows, setToolRows] = useState<McpEnabledServer[]>([]);
  const [protoRows, setProtoRows] = useState<McpProtocolServer[]>([]);
  const [error, setError] = useState<string | null>(null);
  const [busy, setBusy] = useState(false);
  const [query, setQuery] = useState("");
  const [mountedOnly, setMountedOnly] = useState(false);

  useEffect(() => {
    setMountedOnly(readLocalFlag(MOUNTED_ONLY_KEY, false));
  }, []);

  const reload = useCallback(async () => {
    if (!isCloud) {
      setToolRows([]);
      setProtoRows([]);
      return;
    }
    setBusy(true);
    try {
      const [tools, proto] = await Promise.all([
        mcpEnabledCatalog(),
        mcpProtocolCatalog(),
      ]);
      setToolRows(tools);
      setProtoRows(proto);
      setError(null);
    } catch (e) {
      setError(humanizeAgentError(e));
    } finally {
      setBusy(false);
    }
  }, [isCloud]);

  useEffect(() => {
    if (open) void reload();
  }, [open, reload]);

  if (!open) return null;

  return (
    <div
      className={cn(skillSlashMenu, "mcp-tools-panel")}
      role="dialog"
      aria-label="可用 MCP"
      data-testid="mcp-tools-panel"
    >
      <div className="flex items-center justify-between gap-2 px-2 pb-1">
        <Segmented<Tab>
          aria-label="MCP 面板页签"
          size="sm"
          value={tab}
          onChange={setTab}
          options={[
            { value: "tools", label: "工具", testId: "mcp-tab-tools" },
            { value: "resources", label: "资源", testId: "mcp-tab-resources" },
            { value: "prompts", label: "提示", testId: "mcp-tab-prompts" },
          ]}
        />
        <div className="flex gap-1">
          <Button variant="ghost" size="xs" loading={busy} onClick={() => void reload()}>
            刷新
          </Button>
          <Button variant="ghost" size="xs" onClick={onClose}>
            关闭
          </Button>
        </div>
      </div>

      {!isCloud ? (
        <div className={skillSlashEmpty}>
          MCP 仅在云端对话可用。请在模型芯片切换到云端。
        </div>
      ) : error ? (
        <div className={skillSlashEmpty}>{error}</div>
      ) : tab === "tools" ? (
        <ToolsTab
          rows={toolRows}
          query={query}
          onQuery={setQuery}
          mountedOnly={mountedOnly}
          onMountedOnly={(v) => {
            setMountedOnly(v);
            writeLocalFlag(MOUNTED_ONLY_KEY, v);
          }}
          onInsert={onInsert}
          onClose={onClose}
          onGoSettings={() => {
            onClose();
            router.push(settingsCapabilityHref("mcp"));
          }}
        />
      ) : tab === "resources" ? (
        <McpPanelResources rows={protoRows} onInsert={onInsert} onClose={onClose} />
      ) : (
        <McpPanelPrompts rows={protoRows} onInsert={onInsert} onClose={onClose} />
      )}
    </div>
  );
}

function ToolsTab({
  rows,
  query,
  onQuery,
  mountedOnly,
  onMountedOnly,
  onInsert,
  onClose,
  onGoSettings,
}: {
  rows: McpEnabledServer[];
  query: string;
  onQuery: (q: string) => void;
  mountedOnly: boolean;
  onMountedOnly: (v: boolean) => void;
  onInsert: (text: string) => void;
  onClose: () => void;
  onGoSettings: () => void;
}) {
  const [collapsed, setCollapsed] = useState<Record<string, boolean>>({});

  useEffect(() => {
    const init: Record<string, boolean> = {};
    for (const s of rows) {
      init[s.id] = readLocalFlag(FOLD_PREFIX + s.id, false);
    }
    setCollapsed(init);
  }, [rows]);

  const filtered = useMemo(() => {
    const q = query.trim().toLowerCase();
    return rows
      .filter((s) => (mountedOnly ? s.connected : true))
      .map((s) => {
        if (!q) return s;
        const tools = s.tools.filter(
          (t) =>
            t.name.toLowerCase().includes(q) ||
            t.summary.toLowerCase().includes(q) ||
            s.name.toLowerCase().includes(q),
        );
        if (
          tools.length === 0 &&
          !s.name.toLowerCase().includes(q)
        ) {
          return null;
        }
        return { ...s, tools: tools.length ? tools : s.tools };
      })
      .filter(Boolean) as McpEnabledServer[];
  }, [rows, query, mountedOnly]);

  if (rows.length === 0) {
    return (
      <div className={skillSlashEmpty}>
        还没有已启用的 MCP。
        <Button variant="ghost" size="xs" className="ml-1" onClick={onGoSettings}>
          去设置
        </Button>
      </div>
    );
  }

  return (
    <>
      <div className="flex flex-wrap items-center gap-1.5 px-2 pb-1">
        <Input
          size="sm"
          className="min-w-[140px] flex-1"
          placeholder="搜索工具 / 服务器"
          value={query}
          onChange={(e) => onQuery(e.target.value)}
          data-testid="mcp-tools-search"
        />
        <Button
          variant={mountedOnly ? "secondary" : "ghost"}
          size="xs"
          title="只显示已连接（本轮可挂载）"
          onClick={() => onMountedOnly(!mountedOnly)}
        >
          {mountedOnly ? "已挂载" : "全部"}
        </Button>
      </div>
      <div className="max-h-[280px] overflow-auto">
        {filtered.length === 0 ? (
          <div className={skillSlashEmpty}>没有匹配的工具。</div>
        ) : (
          filtered.map((s) => {
            const folded = !!collapsed[s.id];
            return (
              <div
                key={s.id}
                className="border-0 border-b border-solid border-line-soft px-2 py-1.5"
              >
                <button
                  type="button"
                  className="mb-1 flex w-full flex-wrap items-center gap-1.5 border-0 bg-transparent p-0 text-left cursor-pointer"
                  onClick={() => {
                    setCollapsed((prev) => {
                      const next = !prev[s.id];
                      writeLocalFlag(FOLD_PREFIX + s.id, next);
                      return { ...prev, [s.id]: next };
                    });
                  }}
                >
                  <span className="select-none text-faint" aria-hidden>
                    {folded ? "▸" : "▾"}
                  </span>
                  <span className={transportBadge} data-transport={s.transport}>
                    {s.transport}
                  </span>
                  <span className="text-xs font-semibold text-ink">{s.name}</span>
                  <span className={hintLine}>
                    {s.connected ? "就绪" : "未连接"}
                    {s.remote ? " · 远程" : ""}
                    {" · "}
                    {s.tools.length} 工具
                  </span>
                </button>
                {folded ? null : (
                  <VirtualList
                    items={s.tools}
                    estimateHeight={44}
                    threshold={MCP_VIRTUALIZE_THRESHOLD}
                    maxHeight={220}
                    getKey={(t) => t.name}
                    data-testid={`mcp-tools-virt-${s.id}`}
                    renderItem={(t) => (
                      <button
                        type="button"
                        className={skillSlashItem(false)}
                        title={t.detail || t.summary}
                        onClick={() => {
                          onInsert(`请使用 ${s.name}/${t.name} `);
                          onClose();
                        }}
                      >
                        <span className="inline-flex items-center gap-1.5">
                          <ToolAccessBadge access={t.access} compact />
                          <span className={cn(skillSlashName, "font-mono")}>{t.name}</span>
                        </span>
                        {t.summary ? (
                          <span className={skillSlashDesc}>{t.summary}</span>
                        ) : null}
                      </button>
                    )}
                  />
                )}
              </div>
            );
          })
        )}
      </div>
      <p className={`${hintLine} m-0 px-2 pt-1`}>
        点击工具名会插入提示；实际调用仍由模型 + 审批完成。
      </p>
    </>
  );
}
