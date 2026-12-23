"use client";

// MCP server 管理卡（spec-s6 §1）：列表 + 添加/编辑弹窗 + 启停 + 测试连接。
// http 传输强制显示隐私提示（plan v0.4 D12）。
import { useCallback, useEffect, useState } from "react";
import { AgentSectionHead } from "@/components/agent/AgentSectionHead";
import { McpCardGrid } from "@/components/agent/McpCard";
import { McpConfigImportDialog } from "@/components/agent/McpConfigImportDialog";
import { McpFormModal } from "@/components/agent/McpFormModal";
import { McpLogsPanel } from "@/components/agent/McpLogsPanel";
import { McpScanDialog } from "@/components/agent/McpScanDialog";
import { Button } from "@/components/ui/Button";
import { IconButton } from "@/components/ui/IconButton";
import { OpIcon } from "@/components/ui/OpIcons";
import { Dialog } from "@/components/ui/Dialog";
import { InlineAlert } from "@/components/ui/InlineAlert";
import {
  humanizeAgentError,
  mcpConfigExport,
  mcpDiscoverImport,
  mcpDiscoverScan,
  mcpServerList,
  mcpServerRemove,
  mcpServerTest,
  mcpServerToggle,
  mcpServerTools,
} from "@/lib/commands";
import type {
  DiscoveredServer,
  McpServerRow,
  McpServerStatusEvent,
  ToolDescriptor,
} from "@/lib/types";
import { cn } from "@/lib/cn";
import { useTauriEvent } from "@/lib/tauriListen";
import { uiCard, hintLine } from "@/lib/uiText";
import {
  skillTextMatches,
  useSkillPaneSearch,
} from "@/components/settings/skillPaneSearch";

/** null = 关闭；"new" = 添加；id = 编辑 */
type FormState = null | "new" | string;

export function McpSection({
  highlightId = null,
  embedded = false,
  pane = "all",
}: {
  highlightId?: string | null;
  embedded?: boolean;
  /** all=原样；enabled/installed 供设置页头 tab 单挂 */
  pane?: "all" | "enabled" | "installed";
}) {
  const { query, setQuery } = useSkillPaneSearch();
  const showManage = pane === "all" || pane === "installed";
  const [rows, setRows] = useState<McpServerRow[]>([]);
  const [error, setError] = useState<string | null>(null);
  const [form, setForm] = useState<FormState>(null);
  const [busyId, setBusyId] = useState<string | null>(null);
  const [confirmId, setConfirmId] = useState<string | null>(null);
  const [expanded, setExpanded] = useState<string | null>(null);
  const [tools, setTools] = useState<Record<string, ToolDescriptor[]>>({});
  const [toolsLoading, setToolsLoading] = useState(false);
  const [scanOpen, setScanOpen] = useState(false);
  const [scanRows, setScanRows] = useState<DiscoveredServer[]>([]);
  const [scanning, setScanning] = useState(false);
  const [selected, setSelected] = useState<Set<string>>(new Set());
  const [importing, setImporting] = useState(false);
  const [scanMsg, setScanMsg] = useState<string | null>(null);
  const [logsOpen, setLogsOpen] = useState(false);
  const [importOpen, setImportOpen] = useState(false);
  const [statusMsg, setStatusMsg] = useState<string | null>(null);

  const refresh = useCallback(async () => {
    try {
      setRows(await mcpServerList());
      setError(null);
    } catch (e) {
      setError(humanizeAgentError(e));
    }
  }, []);

  useEffect(() => {
    void refresh();
  }, [refresh]);

  useEffect(() => {
    if (typeof window === "undefined") return;
    if (window.location.hash === "#mcp-logs") {
      setLogsOpen(true);
    }
  }, []);

  useTauriEvent<McpServerStatusEvent>("mcp:server_status", (ev) => {
    setRows((prev) =>
      prev.map((r) =>
        r.id === ev.id
          ? { ...r, status: ev.status, statusDetail: ev.detail ?? null }
          : r,
      ),
    );
  });

  // 目录启用因缺 env 跳转过来时，自动打开编辑以便填写。
  useEffect(() => {
    if (!highlightId || rows.length === 0) return;
    const row = rows.find((r) => r.id === highlightId);
    if (!row) return;
    if (row.env.some(([, v]) => !v.trim())) {
      setForm(highlightId);
    }
  }, [highlightId, rows]);

  useEffect(() => {
    if (!expanded || tools[expanded] || toolsLoading) return;
    setToolsLoading(true);
    mcpServerTools(expanded)
      .then((list) => {
        const sorted = [...list].sort((a, b) => a.name.localeCompare(b.name));
        setTools((prev) => ({ ...prev, [expanded]: sorted }));
      })
      .catch(() => setTools((prev) => ({ ...prev, [expanded]: [] })))
      .finally(() => setToolsLoading(false));
  }, [expanded, tools, toolsLoading]);

  async function toggle(id: string, enable: boolean) {
    setBusyId(id);
    try {
      await mcpServerToggle(id, enable);
      setError(null);
      await refresh();
    } catch (e) {
      setError(humanizeAgentError(e));
    } finally {
      setBusyId(null);
    }
  }

  async function test(id: string) {
    setBusyId(id);
    try {
      await mcpServerTest(id);
      setError(null);
      setTools((prev) => {
        if (!(id in prev)) return prev;
        const next = { ...prev };
        delete next[id];
        return next;
      });
      await refresh();
      setExpanded(id);
    } catch (e) {
      setError(humanizeAgentError(e));
    } finally {
      setBusyId(null);
    }
  }

  const editing =
    typeof form === "string" && form !== "new"
      ? (rows.find((r) => r.id === form) ?? null)
      : null;
  const scoped = rows.filter((r) => {
    if (pane === "enabled") return r.enabled;
    if (pane === "installed") return !r.enabled;
    return true;
  });
  const visible = scoped.filter((r) =>
    skillTextMatches(query, [r.name, r.id, r.transport, r.command, r.url])
  );
  const searchMiss =
    query.trim().length > 0 && visible.length === 0 && scoped.length > 0;

  function toggleSel(sig: string) {
    setSelected((prev) => {
      const next = new Set(prev);
      if (next.has(sig)) next.delete(sig);
      else next.add(sig);
      return next;
    });
  }

  async function runScan() {
    setScanning(true);
    setScanMsg(null);
    try {
      const found = await mcpDiscoverScan();
      setScanRows(found);
      setSelected(new Set(found.filter((r) => !r.imported).map((r) => r.signature)));
      setScanOpen(true);
      setError(null);
    } catch (e) {
      setError(humanizeAgentError(e));
    } finally {
      setScanning(false);
    }
  }

  async function importSelected() {
    setImporting(true);
    try {
      const report = await mcpDiscoverImport([...selected]);
      setScanMsg(
        `已导入 ${report.inserted} 条，跳过 ${report.skipped} 条。导入后默认停用，逐个「测试/启用」生效。`
      );
      await refresh();
      const found = await mcpDiscoverScan();
      setScanRows(found);
      setSelected(new Set(found.filter((r) => !r.imported).map((r) => r.signature)));
      setError(null);
    } catch (e) {
      setError(humanizeAgentError(e));
    } finally {
      setImporting(false);
    }
  }

  return (
    <>
      <div
        className={embedded ? "flex flex-col gap-3" : uiCard}
        data-testid="mcp-section"
      >
        {showManage || !embedded ? (
          <AgentSectionHead
            title={embedded ? undefined : "MCP"}
            actions={
              showManage ? (
                <>
                  <Button variant="primary" size="sm" onClick={() => setForm("new")}>
                    <OpIcon name="plus" />
                    接入
                  </Button>
                  <IconButton
                    label="扫描本机"
                    icon="scan"
                    variant="secondary"
                    loading={scanning}
                    onClick={() => void runScan()}
                  />
                  <IconButton
                    label="导入配置"
                    icon="import"
                    variant="secondary"
                    onClick={() => setImportOpen(true)}
                  />
                  <IconButton
                    label="导出"
                    icon="export"
                    onClick={() => {
                      void (async () => {
                        try {
                          const json = await mcpConfigExport();
                          await navigator.clipboard.writeText(json);
                          setStatusMsg("已复制 mcp.json（密钥已占位 ***）");
                          setError(null);
                        } catch (e) {
                          setError(humanizeAgentError(e));
                        }
                      })();
                    }}
                  />
                  {embedded ? null : (
                    <Button
                      id="mcp-logs"
                      variant="ghost"
                      size="sm"
                      onClick={() => setLogsOpen(true)}
                    >
                      日志
                    </Button>
                  )}
                </>
              ) : (
                <Button
                  id="mcp-logs"
                  variant="ghost"
                  size="sm"
                  onClick={() => setLogsOpen(true)}
                >
                  日志
                </Button>
              )
            }
          />
        ) : null}

        <InlineAlert>{error}</InlineAlert>
        <InlineAlert tone="status">{statusMsg}</InlineAlert>

        {searchMiss ? (
          <div className="flex flex-wrap items-center gap-2 py-2">
            <p className={cn(hintLine, "m-0")}>没有匹配的 MCP。</p>
            <IconButton
              label="清除搜索"
              icon="close"
              size="xs"
              onClick={() => setQuery("")}
            />
          </div>
        ) : scoped.length === 0 ? (
          <p className={hintLine}>
            {pane === "enabled"
              ? "还没有已启用的 MCP。"
              : pane === "installed"
                ? "没有已接入但未启用的 MCP。"
                : "还没有接 MCP server。点「接入」或「扫描本机」；接上后可在对话里调用它的工具。"}
          </p>
        ) : (
          <McpCardGrid
            rows={visible}
            highlightId={highlightId}
            expandedId={expanded}
            busyId={busyId}
            tools={tools}
            toolsLoading={toolsLoading}
            onToggleExpand={(id) =>
              setExpanded((cur) => (cur === id ? null : id))
            }
            onTest={(id) => void test(id)}
            onToggle={(id, enable) => void toggle(id, enable)}
            onEdit={setForm}
            onRemove={setConfirmId}
            onChanged={() => void refresh()}
          />
        )}

        <p className={cn(hintLine, "mt-2.5")}>
          支持 stdio（本机）与 Streamable HTTP（远程）。新接入默认停用；权限与确认在「设置 ·
          权限与工具」。
        </p>
      </div>

      {form !== null ? (
        <McpFormModal
          row={editing}
          onClose={() => setForm(null)}
          onSaved={async () => {
            setForm(null);
            await refresh();
          }}
        />
      ) : null}

      <McpScanDialog
        open={scanOpen}
        onClose={() => setScanOpen(false)}
        rows={scanRows}
        selected={selected}
        importing={importing}
        scanMsg={scanMsg}
        onToggle={toggleSel}
        onImport={() => void importSelected()}
      />

      <McpLogsPanel open={logsOpen} onClose={() => setLogsOpen(false)} />

      <McpConfigImportDialog
        open={importOpen}
        onClose={() => setImportOpen(false)}
        onImported={() => void refresh()}
      />

      <Dialog
        open={!!confirmId}
        onClose={() => setConfirmId(null)}
        title="删除这条 MCP 配置？"
        titleId="mcp-remove-title"
        description="只删配置与连接，不删本机文件。"
        actions={
          <>
            <Button variant="ghost" size="sm" onClick={() => setConfirmId(null)}>
              算了
            </Button>
            <Button
              variant="danger"
              size="sm"
              onClick={async () => {
                const id = confirmId;
                setConfirmId(null);
                if (!id) return;
                try {
                  await mcpServerRemove(id);
                  await refresh();
                } catch (e) {
                  setError(humanizeAgentError(e));
                }
              }}
            >
              删除
            </Button>
          </>
        }
      />
    </>
  );
}
