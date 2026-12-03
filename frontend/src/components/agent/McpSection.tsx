"use client";

// MCP server 管理卡（spec-s6 §1）：列表 + 添加/编辑弹窗 + 启停 + 测试连接。
// http 传输强制显示隐私提示（plan v0.4 D12）。
import { useCallback, useEffect, useState } from "react";
import { ToolAccessBadge } from "@/components/agent/ToolAccessBadge";
import { Button } from "@/components/ui/Button";
import {
  humanizeAgentError,
  mcpDiscoverImport,
  mcpDiscoverScan,
  mcpServerList,
  mcpServerRemove,
  mcpServerSave,
  mcpServerTest,
  mcpServerToggle,
  mcpServerTools,
} from "@/lib/commands";
import { useEscapeKey } from "@/hooks/useEscapeKey";
import type { DiscoveredServer, McpServerRow, ToolDescriptor } from "@/lib/types";

/** null = 关闭；"new" = 添加；id = 编辑 */
type FormState = null | "new" | string;

export function McpSection({
  highlightId = null,
  embedded = false,
}: {
  highlightId?: string | null;
  /** 置于设置壳内时隐藏重复标题 */
  embedded?: boolean;
}) {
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

  const closeScan = useCallback(() => setScanOpen(false), []);
  const closeConfirm = useCallback(() => setConfirmId(null), []);
  useEscapeKey(scanOpen, closeScan);
  useEscapeKey(!!confirmId, closeConfirm);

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
      <div className="card agent-card" data-testid="mcp-section">
        <div className="agent-section-head">
          {embedded ? null : <p className="card-title">MCP</p>}
          <div className="agent-section-actions">
            <Button variant="primary" size="sm" onClick={() => setForm("new")}>
              ＋ 接入
            </Button>
            <Button
              variant="secondary"
              size="sm"
              loading={scanning}
              onClick={() => void runScan()}
            >
              {scanning ? "扫描中…" : "扫描本机"}
            </Button>
          </div>
        </div>

        {error ? <p className="model-error" role="alert">{error}</p> : null}

        {rows.length === 0 ? (
          <p className="hint-line">
            还没有接 MCP server。点「接入」或「扫描本机」；接上后可在对话里调用它的工具。
          </p>
        ) : (
          <div className="agent-list">
            {rows.map((r) => (
              <div
                key={r.id}
                className="agent-row"
                data-testid="mcp-row"
                data-capability-id={r.id}
                data-highlight={highlightId === r.id ? "1" : undefined}
              >
                <div
                  className="agent-row-main"
                  role={r.toolCount > 0 ? "button" : undefined}
                  tabIndex={r.toolCount > 0 ? 0 : undefined}
                  onClick={() => {
                    if (r.toolCount > 0) {
                      setExpanded(expanded === r.id ? null : r.id);
                    }
                  }}
                  onKeyDown={(e) => {
                    if (r.toolCount === 0) return;
                    if (e.key === "Enter" || e.key === " ") {
                      e.preventDefault();
                      setExpanded(expanded === r.id ? null : r.id);
                    }
                  }}
                >
                  <span className="agent-transport" data-transport={r.transport}>
                    {r.transport}
                  </span>
                  <span className="agent-name">{r.name}</span>
                  <span className="hint-line">
                    {r.toolCount > 0 ? `${r.toolCount} 个工具` : "未取到工具"}
                  </span>
                  {r.toolCount > 0 ? (
                    <span className="agent-chevron" aria-hidden="true">
                      {expanded === r.id ? "▾" : "▸"}
                    </span>
                  ) : null}
                </div>
                <div className="agent-row-actions">
                  <Button
                    variant="ghost"
                    size="xs"
                    loading={busyId === r.id}
                    onClick={() => void test(r.id)}
                  >
                    测试
                  </Button>
                  <Button
                    variant={r.enabled ? "danger" : "secondary"}
                    size="xs"
                    disabled={busyId === r.id}
                    onClick={() => void toggle(r.id, !r.enabled)}
                  >
                    {r.enabled ? "停用" : "启用"}
                  </Button>
                  <Button variant="ghost" size="xs" onClick={() => setForm(r.id)}>
                    编辑
                  </Button>
                  <Button
                    variant="ghost"
                    size="xs"
                    onClick={() => setConfirmId(r.id)}
                  >
                    删除
                  </Button>
                </div>
                {expanded === r.id && r.toolCount > 0 ? (
                  <div className="agent-tool-grid" data-testid={`tools-of-${r.id}`}>
                    {toolsLoading && !tools[r.id] ? (
                      <p className="hint-line">拉取工具清单…</p>
                    ) : null}
                    {tools[r.id]?.map((t) => (
                      <div key={t.name} className="agent-tool-line">
                        <ToolAccessBadge access={t.access} compact />
                        <span className="agent-tool-name">{t.name}</span>
                        <span className="agent-tool-summary">
                          {t.summary || "—"}
                        </span>
                      </div>
                    ))}
                    {tools[r.id] && tools[r.id].length === 0 ? (
                      <p className="hint-line">
                        工具缓存为空——点「测试」重新连接获取。
                      </p>
                    ) : null}
                  </div>
                ) : null}
              </div>
            ))}
          </div>
        )}

        <p className="hint-line agent-section-foot">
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

      {scanOpen ? (
        <div
          className="mconfirm"
          role="dialog"
          aria-modal="true"
          aria-labelledby="mcp-scan-title"
        >
          <div className="mconfirm-box agent-form" data-testid="scan-modal">
            <p className="mconfirm-title" id="mcp-scan-title">
              扫描本机 MCP 配置
            </p>
            <p className="mconfirm-sub">
              来源：Cursor / Claude / VS Code / Windsurf 等客户端配置，以及应用自带
              mcp manifest。导入后默认停用。
            </p>
            {scanRows.length === 0 ? (
              <p className="hint-line">没扫到任何 MCP 配置。</p>
            ) : (
              <div className="agent-list">
                {scanRows.map((r) => (
                  <div key={r.signature} className="agent-row" data-testid="scan-row">
                    <div className="agent-row-main">
                      <input
                        type="checkbox"
                        aria-label={`选择 ${r.name}`}
                        disabled={r.imported}
                        checked={selected.has(r.signature)}
                        onChange={() => toggleSel(r.signature)}
                      />
                      <span className="agent-transport" data-transport={r.transport}>
                        {r.transport}
                      </span>
                      <span className="agent-name">{r.name}</span>
                      <span className="hint-line">
                        {r.source}
                        {r.imported ? " · 已导入" : ""}
                      </span>
                    </div>
                    <div className="agent-row-actions">
                      <span className="hint-line">
                        {r.transport === "stdio" ? r.command : r.url}
                      </span>
                    </div>
                  </div>
                ))}
              </div>
            )}
            {scanMsg ? <p className="hint-line">{scanMsg}</p> : null}
            <div className="mconfirm-actions">
              <Button variant="ghost" size="sm" onClick={closeScan}>
                关闭
              </Button>
              <Button
                variant="primary"
                size="sm"
                loading={importing}
                disabled={selected.size === 0}
                onClick={() => void importSelected()}
              >
                {importing ? "导入中…" : `导入选中（${selected.size}）`}
              </Button>
            </div>
          </div>
        </div>
      ) : null}

      {confirmId ? (
        <div
          className="mconfirm"
          role="dialog"
          aria-modal="true"
          aria-labelledby="mcp-remove-title"
        >
          <div className="mconfirm-box">
            <p className="mconfirm-title" id="mcp-remove-title">
              删除这条 MCP 配置？
            </p>
            <p className="mconfirm-sub">只删配置与连接，不删本机文件。</p>
            <div className="mconfirm-actions">
              <Button variant="ghost" size="sm" onClick={closeConfirm}>
                算了
              </Button>
              <Button
                variant="danger"
                size="sm"
                onClick={async () => {
                  const id = confirmId;
                  setConfirmId(null);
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
            </div>
          </div>
        </div>
      ) : null}
    </>
  );
}

function McpFormModal({
  row,
  onClose,
  onSaved,
}: {
  row: McpServerRow | null;
  onClose: () => void;
  onSaved: () => Promise<void>;
}) {
  const [name, setName] = useState(row?.name ?? "");
  const [transport, setTransport] = useState<"stdio" | "http">(
    row?.transport ?? "stdio"
  );
  const [command, setCommand] = useState(row?.command ?? "");
  const [args, setArgs] = useState(row?.args.join(" ") ?? "");
  const [url, setUrl] = useState(row?.url ?? "");
  const [auth, setAuth] = useState(
    row?.headers.find(([k]) => k.toLowerCase() === "authorization")?.[1] ?? ""
  );
  const [error, setError] = useState<string | null>(null);
  const [saving, setSaving] = useState(false);
  useEscapeKey(true, onClose);

  async function save() {
    setSaving(true);
    setError(null);
    try {
      await mcpServerSave({
        id: row?.id,
        name: name.trim(),
        transport,
        command: transport === "stdio" ? command.trim() : null,
        args:
          transport === "stdio"
            ? args.trim().split(/\s+/).filter(Boolean)
            : [],
        url: transport === "http" ? url.trim() : null,
        headers:
          transport === "http" && auth.trim()
            ? [["Authorization", auth.trim()]]
            : [],
        env: [],
      });
      await onSaved();
    } catch (e) {
      setError(humanizeAgentError(e));
    } finally {
      setSaving(false);
    }
  }

  return (
    <div
      className="mconfirm"
      role="dialog"
      aria-modal="true"
      aria-labelledby="mcp-form-title"
    >
      <div className="mconfirm-box agent-form">
        <p className="mconfirm-title" id="mcp-form-title">
          {row ? "编辑 MCP server" : "接入 MCP server"}
        </p>

        <label className="agent-field">
          <span>名称</span>
          <input
            value={name}
            onChange={(e) => setName(e.target.value)}
            placeholder="例：文件检索"
          />
        </label>

        <div className="agent-field">
          <span>传输</span>
          <div className="agent-transport-pick">
            <Button
              variant={transport === "stdio" ? "secondary" : "ghost"}
              size="xs"
              onClick={() => setTransport("stdio")}
            >
              stdio（本机）
            </Button>
            <Button
              variant={transport === "http" ? "secondary" : "ghost"}
              size="xs"
              onClick={() => setTransport("http")}
            >
              http（远程）
            </Button>
          </div>
        </div>

        {transport === "stdio" ? (
          <>
            <label className="agent-field">
              <span>可执行文件路径</span>
              <input
                value={command}
                onChange={(e) => setCommand(e.target.value)}
                placeholder="例：/usr/local/bin/mcp-server-fs"
              />
            </label>
            <label className="agent-field">
              <span>启动参数（空格分隔）</span>
              <input
                value={args}
                onChange={(e) => setArgs(e.target.value)}
                placeholder="--root ~/docs"
              />
            </label>
          </>
        ) : (
          <>
            <label className="agent-field">
              <span>端点 URL</span>
              <input
                value={url}
                onChange={(e) => setUrl(e.target.value)}
                placeholder="https://mcp.example.com/v1"
              />
            </label>
            <label className="agent-field">
              <span>Authorization（可留空）</span>
              <input
                value={auth}
                onChange={(e) => setAuth(e.target.value)}
                placeholder="Bearer sk-…"
              />
            </label>
          </>
        )}

        {transport === "http" ? (
          <p className="agent-privacy" data-testid="privacy-hint">
            ⚠ 远程工具由外部服务处理：对话参数会发往 {url || "该地址"}。记忆与人格上下文不会出设备。
          </p>
        ) : null}

        {error ? <p className="model-error" role="alert">{error}</p> : null}

        <div className="mconfirm-actions">
          <Button variant="ghost" size="sm" onClick={onClose}>
            取消
          </Button>
          <Button
            variant="primary"
            size="sm"
            loading={saving}
            disabled={!name.trim()}
            onClick={() => void save()}
          >
            {saving ? "保存中…" : "保存"}
          </Button>
        </div>
      </div>
    </div>
  );
}
