"use client";

// 能力目录（plan-capability-market/v1 §6）：策展列表 + 折叠本机区。
import { useCallback, useEffect, useMemo, useState } from "react";
import {
  humanizeAgentError,
  marketCatalog,
  marketInstall,
  mcpServerToggle,
  skillToggle,
} from "@/lib/commands";
import type {
  MarketCatalogView,
  MarketInstallState,
  MarketLocalCapability,
  MarketMergedItem,
} from "@/lib/types";

export type CapabilityMarketKind = "mcp" | "skill";

function stateLabel(s: MarketInstallState): string {
  switch (s) {
    case "not_installed":
      return "未安装";
    case "installed_disabled":
      return "已安装 · 未启用";
    case "installed_enabled":
      return "已启用";
    case "update_available":
      return "可更新";
    case "local_present":
      return "本机已有";
    default:
      return s;
  }
}

function originLabel(o: string): string {
  switch (o) {
    case "market":
      return "目录";
    case "manual":
      return "手动";
    case "discover":
      return "扫描";
    case "remote_url":
      return "远端";
    case "auto_extract":
      return "自动提取";
    case "builtin":
      return "内置";
    default:
      return o;
  }
}

function primaryAction(item: MarketMergedItem): "install" | "enable" | "disable" | "scan" | null {
  if (item.install.discoverHint) return "scan";
  switch (item.state) {
    case "not_installed":
      return "install";
    case "installed_disabled":
    case "local_present":
    case "update_available":
      return item.local && !item.local.enabled ? "enable" : item.local?.enabled ? "disable" : "enable";
    case "installed_enabled":
      return "disable";
    default:
      return null;
  }
}

export function MarketSection({
  onManage,
  kindFilter,
}: {
  onManage: (tab: CapabilityMarketKind, localId?: string) => void;
  /** 嵌在 MCP/Skill 页时锁定 kind，并隐藏「全部/MCP/Skill」切换 */
  kindFilter?: CapabilityMarketKind;
}) {
  const [view, setView] = useState<MarketCatalogView | null>(null);
  const [error, setError] = useState<string | null>(null);
  const [statusMsg, setStatusMsg] = useState<string | null>(null);
  const [query, setQuery] = useState("");
  const [kind, setKind] = useState<"all" | "mcp" | "skill">(kindFilter ?? "all");
  const [stateFilter, setStateFilter] = useState<"all" | "not_installed" | "installed" | "enabled">(
    "all",
  );
  const [busyId, setBusyId] = useState<string | null>(null);
  const [localOpen, setLocalOpen] = useState(false);
  const [installFor, setInstallFor] = useState<MarketMergedItem | null>(null);
  const [fieldValues, setFieldValues] = useState<Record<string, string>>({});

  useEffect(() => {
    if (kindFilter) setKind(kindFilter);
  }, [kindFilter]);

  const reload = useCallback(async (force = false) => {
    setError(null);
    try {
      const v = await marketCatalog(force);
      setView(v);
      if (v.refreshError) {
        setError(humanizeAgentError(v.refreshError));
      }
    } catch (e) {
      setError(humanizeAgentError(e));
    }
  }, []);

  useEffect(() => {
    void reload(false);
  }, [reload]);

  const effectiveKind = kindFilter ?? kind;

  const items = useMemo(() => {
    if (!view) return [];
    const q = query.trim().toLowerCase();
    return view.catalogItems.filter((it) => {
      if (effectiveKind !== "all" && it.kind !== effectiveKind) return false;
      if (stateFilter === "not_installed" && it.state !== "not_installed") return false;
      if (
        stateFilter === "installed" &&
        it.state !== "installed_disabled" &&
        it.state !== "local_present" &&
        it.state !== "update_available"
      )
        return false;
      if (stateFilter === "enabled" && it.state !== "installed_enabled") return false;
      if (!q) return true;
      return (
        it.name.toLowerCase().includes(q) ||
        it.summary.toLowerCase().includes(q) ||
        it.id.toLowerCase().includes(q) ||
        it.tags.some((t) => t.toLowerCase().includes(q))
      );
    });
  }, [view, query, effectiveKind, stateFilter]);

  const localOnly = (view?.localOnly ?? []).filter((row) =>
    effectiveKind === "all" ? true : row.kind === effectiveKind
  );

  async function doInstall(item: MarketMergedItem, fields?: Record<string, string>) {
    setBusyId(item.id);
    setError(null);
    setStatusMsg(null);
    try {
      await marketInstall(item.id, fields);
      setInstallFor(null);
      setFieldValues({});
      setStatusMsg(`已安装 ${item.name}，仍为停用。`);
      await reload(false);
    } catch (e) {
      setError(humanizeAgentError(e));
    } finally {
      setBusyId(null);
    }
  }

  async function toggleLocal(item: MarketMergedItem, enable: boolean) {
    if (!item.local) return;
    setBusyId(item.id);
    setError(null);
    try {
      if (item.kind === "mcp") await mcpServerToggle(item.local.id, enable);
      else await skillToggle(item.local.id, enable);
      setStatusMsg(enable ? `已启用 ${item.name}` : `已停用 ${item.name}`);
      await reload(false);
    } catch (e) {
      setError(humanizeAgentError(e));
    } finally {
      setBusyId(null);
    }
  }

  function onPrimary(item: MarketMergedItem) {
    const act = primaryAction(item);
    if (act === "scan") {
      onManage("mcp");
      return;
    }
    if (act === "install") {
      const need = item.install.requiresUserFields ?? [];
      if (need.length > 0) {
        setFieldValues(Object.fromEntries(need.map((k) => [k, ""])));
        setInstallFor(item);
        return;
      }
      void doInstall(item);
      return;
    }
    if (act === "enable") void toggleLocal(item, true);
    if (act === "disable") void toggleLocal(item, false);
  }

  const title =
    kindFilter === "mcp"
      ? "MCP 目录"
      : kindFilter === "skill"
        ? "Skill 目录"
        : "能力目录";
  const blurb =
    kindFilter === "mcp"
      ? "发现并安装策展 MCP。安装后默认停用，启用才会进入云端对话。"
      : kindFilter === "skill"
        ? "发现并安装策展 Skill。安装后默认停用，启用才会进入云端对话。"
        : "发现并安装策展 MCP / Skill。安装后默认停用，启用才会进入云端对话。";

  return (
    <div className="card agent-card" data-testid="market-section">
      <p className="card-title">{title}</p>
      <p className="hint-line">{blurb}</p>
      {error && <p className="model-error">{error}</p>}
      {statusMsg && (
        <p className="hint-line" role="status" aria-atomic="true">
          {statusMsg}
        </p>
      )}

      <div className="agent-row-actions" style={{ marginBottom: 8, flexWrap: "wrap", gap: 8 }}>
        <input
          className="agent-input"
          placeholder={kindFilter ? `搜索${kindFilter === "mcp" ? " MCP" : " Skill"}…` : "搜索能力…"}
          value={query}
          onChange={(e) => setQuery(e.target.value)}
          aria-label={kindFilter ? `搜索${kindFilter}` : "搜索能力"}
          style={{ flex: 1, minWidth: 140 }}
        />
        <button type="button" className="btn-ghost" onClick={() => void reload(true)}>
          刷新目录
        </button>
      </div>

      <div className="agent-row-actions" style={{ marginBottom: 8, flexWrap: "wrap", gap: 6 }}>
        {!kindFilter &&
          (["all", "mcp", "skill"] as const).map((k) => (
            <button
              key={k}
              type="button"
              className={kind === k ? "btn" : "btn-ghost"}
              aria-pressed={kind === k}
              onClick={() => setKind(k)}
            >
              {k === "all" ? "全部" : k === "mcp" ? "MCP" : "Skill"}
            </button>
          ))}
        {!kindFilter ? <span className="hint-line">·</span> : null}
        {(
          [
            ["all", "状态·全部"],
            ["not_installed", "未安装"],
            ["installed", "已装"],
            ["enabled", "已启用"],
          ] as const
        ).map(([k, label]) => (
          <button
            key={k}
            type="button"
            className={stateFilter === k ? "btn" : "btn-ghost"}
            aria-pressed={stateFilter === k}
            onClick={() => setStateFilter(k)}
          >
            {label}
          </button>
        ))}
      </div>

      <p className="hint-line">
        数据源：
        {view?.source === "seed" ? "种子" : view?.source === "cache" ? "缓存" : "网络"}
        {view?.fetchedAt ? ` · ${view.fetchedAt}` : " · 发版内置"}
      </p>

      {!view ? (
        <p className="hint-line" aria-busy="true">
          加载中…
        </p>
      ) : items.length === 0 ? (
        <p className="hint-line">
          没有匹配的能力。
          <button
            type="button"
            className="btn-ghost"
            onClick={() => {
              setQuery("");
              if (!kindFilter) setKind("all");
              setStateFilter("all");
            }}
          >
            清除筛选
          </button>
        </p>
      ) : (
        <div className="agent-list">
          {items.map((it) => {
            const act = primaryAction(it);
            const label =
              act === "install"
                ? "安装"
                : act === "enable"
                  ? "启用"
                  : act === "disable"
                    ? "停用"
                    : act === "scan"
                      ? "去扫描"
                      : null;
            return (
              <div key={it.id} className="agent-row" data-testid="market-row">
                <div className="agent-row-main">
                  <span className="agent-transport">{it.kind === "mcp" ? "MCP" : "Skill"}</span>
                  <span className="agent-name">{it.name}</span>
                  <span className="hint-line">{it.summary}</span>
                  <span className="hint-line">
                    {stateLabel(it.state)}
                    {it.local ? ` · ${originLabel(it.local.origin)}` : ""}
                    {it.state === "update_available" ? " · 有新版本（卸载后重装）" : ""}
                  </span>
                </div>
                <div className="agent-row-actions">
                  {label && (
                    <button
                      type="button"
                      className={act === "disable" ? "btn-danger" : "btn"}
                      disabled={busyId === it.id}
                      onClick={() => onPrimary(it)}
                    >
                      {busyId === it.id ? "…" : label}
                    </button>
                  )}
                  {it.local && (
                    <button
                      type="button"
                      className="btn-ghost"
                      onClick={() =>
                        onManage(it.kind === "mcp" ? "mcp" : "skill", it.local?.id)
                      }
                    >
                      管理
                    </button>
                  )}
                </div>
              </div>
            );
          })}
        </div>
      )}

      {localOnly.length > 0 && (
        <details
          open={localOpen}
          onToggle={(e) => setLocalOpen((e.target as HTMLDetailsElement).open)}
          style={{ marginTop: 12 }}
        >
          <summary className="hint-line" style={{ cursor: "pointer" }}>
            本机另有 {localOnly.length} 项（策展未收录）
          </summary>
          <div className="agent-list" style={{ marginTop: 8 }}>
            {localOnly.map((row) => (
              <LocalRow key={`${row.kind}:${row.id}`} row={row} onManage={onManage} reload={() => void reload(false)} />
            ))}
          </div>
        </details>
      )}

      {installFor && (
        <div className="mconfirm-backdrop" role="presentation">
          <div className="mconfirm" role="dialog" aria-modal="true" aria-labelledby="market-install-title">
            <p className="mconfirm-title" id="market-install-title">
              安装「{installFor.name}」
            </p>
            <p className="hint-line">
              {installFor.kind.toUpperCase()} · {installFor.publisher} · v{installFor.version}
            </p>
            <p className="hint-line">将写入本机并保持停用，启用前不会调用。</p>
            {(installFor.install.envKeys ?? []).length > 0 && (
              <p className="hint-line">
                安装后请到 MCP 页填写环境变量：
                {(installFor.install.envKeys ?? []).join("、")}
              </p>
            )}
            {(installFor.install.requiresUserFields ?? []).map((key, idx) => (
              <label key={key} className="agent-field">
                {key === "roots"
                  ? "授权目录 roots"
                  : key === "databaseUrl"
                    ? "数据库连接串 databaseUrl"
                    : key}
                <input
                  className="agent-input"
                  value={fieldValues[key] ?? ""}
                  onChange={(e) =>
                    setFieldValues((prev) => ({ ...prev, [key]: e.target.value }))
                  }
                  placeholder={
                    key === "roots"
                      ? "/Users/you/Projects"
                      : key === "databaseUrl"
                        ? "postgresql://user:pass@localhost/db"
                        : key
                  }
                  autoFocus={idx === 0}
                />
              </label>
            ))}
            {(installFor.install.transport === "http" ||
              (installFor.risk === "remote" && installFor.kind === "mcp")) && (
              <p className="model-error">
                该工具可能把对话参数发往外部服务；启用前请确认隐私提示。
              </p>
            )}
            <div className="mconfirm-actions">
              <button
                type="button"
                className="btn-ghost"
                onClick={() => {
                  setInstallFor(null);
                  setFieldValues({});
                }}
              >
                取消
              </button>
              <button
                type="button"
                className="btn"
                disabled={
                  busyId === installFor.id ||
                  (installFor.install.requiresUserFields ?? []).some(
                    (k) => !(fieldValues[k] ?? "").trim(),
                  )
                }
                onClick={() => {
                  const fields: Record<string, string> = {};
                  for (const [k, v] of Object.entries(fieldValues)) {
                    fields[k] = v.trim();
                  }
                  void doInstall(installFor, fields);
                }}
              >
                确认安装
              </button>
            </div>
          </div>
        </div>
      )}
    </div>
  );
}

function LocalRow({
  row,
  onManage,
  reload,
}: {
  row: MarketLocalCapability;
  onManage: (tab: CapabilityMarketKind, localId?: string) => void;
  reload: () => void;
}) {
  const [busy, setBusy] = useState(false);
  const readonly = row.origin === "builtin";
  return (
    <div className="agent-row">
      <div className="agent-row-main">
        <span className="agent-transport">{row.kind === "mcp" ? "MCP" : "Skill"}</span>
        <span className="agent-name">{row.name}</span>
        <span className="hint-line">
          {originLabel(row.origin)}
          {row.draft ? " · 草稿" : ""}
          {row.enabled ? " · 已启用" : " · 未启用"}
        </span>
      </div>
      <div className="agent-row-actions">
        {!readonly && (
          <button
            type="button"
            className={row.enabled ? "btn-danger" : "btn"}
            disabled={busy}
            onClick={() => {
              setBusy(true);
              const run =
                row.kind === "mcp"
                  ? mcpServerToggle(row.id, !row.enabled)
                  : skillToggle(row.id, !row.enabled);
              void run
                .then(reload)
                .catch(() => undefined)
                .finally(() => setBusy(false));
            }}
          >
            {row.enabled ? "停用" : "启用"}
          </button>
        )}
        <button
          type="button"
          className="btn-ghost"
          onClick={() => onManage(row.kind === "mcp" ? "mcp" : "skill", row.id)}
        >
          {readonly ? "说明" : "管理"}
        </button>
      </div>
    </div>
  );
}
