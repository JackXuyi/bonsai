"use client";

// 能力目录（plan-capability-market/v1 §6）：策展列表 + 折叠本机区。
import { useCallback, useEffect, useMemo, useState } from "react";
import {
  AgentList,
  AgentName,
  AgentRow,
  AgentRowActions,
  AgentRowHeader,
  AgentRowMain,
  AgentRowTitle,
} from "@/components/agent/AgentRow";
import { transportBadge } from "@/components/agent/agentChrome";
import {
  MarketCardGrid,
  MarketCardSkeletonGrid,
} from "@/components/agent/MarketCard";
import { Badge } from "@/components/ui/Badge";
import { cn } from "@/lib/cn";
import { Button } from "@/components/ui/Button";
import { IconButton } from "@/components/ui/IconButton";
import { Dialog } from "@/components/ui/Dialog";
import { Field } from "@/components/ui/Field";
import { InlineAlert } from "@/components/ui/InlineAlert";
import { Input } from "@/components/ui/Input";
import { Segmented } from "@/components/ui/Segmented";
import { VirtualList } from "@/components/ui/VirtualList";
import { MCP_VIRTUALIZE_THRESHOLD } from "@/lib/virtualWindow";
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
import { uiCard, cardTitle, hintLine } from "@/lib/uiText";
import {
  skillTextMatches,
  useSkillPaneSearch,
} from "@/components/settings/skillPaneSearch";

export type CapabilityMarketKind = "mcp" | "skill";

type StateFilter = "all" | "not_installed" | "installed" | "enabled";
type KindFilter = "all" | "mcp" | "skill";

function stateLabel(s: MarketInstallState): string {
  switch (s) {
    case "not_installed":
      return "未安装";
    case "installed_disabled":
      return "未启用";
    case "installed_enabled":
      return "已启用";
    case "update_available":
      return "可更新";
    case "local_present":
      return "本机";
    default:
      return s;
  }
}

function stateTone(s: MarketInstallState): "neutral" | "accent" | "ok" | "warn" {
  switch (s) {
    case "installed_enabled":
      return "ok";
    case "update_available":
      return "warn";
    case "installed_disabled":
    case "local_present":
      return "accent";
    default:
      return "neutral";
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

function actionVariant(
  act: "install" | "enable" | "disable" | "scan",
): "primary" | "secondary" | "danger" {
  if (act === "disable") return "danger";
  if (act === "scan") return "secondary";
  return "primary";
}

function fieldLabel(key: string): string {
  if (key === "roots") return "授权目录 roots";
  if (key === "databaseUrl") return "数据库连接串 databaseUrl";
  return key;
}

function fieldPlaceholder(key: string): string {
  if (key === "roots") return "/Users/you/Projects";
  if (key === "databaseUrl") return "postgresql://user:pass@localhost/db";
  return key;
}

const KIND_OPTIONS: { value: KindFilter; label: string }[] = [
  { value: "all", label: "全部" },
  { value: "mcp", label: "MCP" },
  { value: "skill", label: "Skill" },
];

const STATE_OPTIONS: { value: StateFilter; label: string }[] = [
  { value: "all", label: "全部" },
  { value: "not_installed", label: "未安装" },
  { value: "installed", label: "已装" },
  { value: "enabled", label: "已启用" },
];

export function MarketSection({
  onManage,
  kindFilter,
  /** 设置右栏内嵌：列表随外层滚，禁止 VirtualList 内层滚动 */
  embedInPane = false,
  /** Skill / MCP 页头市场：只列未安装，搜索走页头 */
  headerMarket = false,
}: {
  onManage: (tab: CapabilityMarketKind, localId?: string) => void;
  /** 嵌在 MCP/Skill 页时锁定 kind，并隐藏「全部/MCP/Skill」切换 */
  kindFilter?: CapabilityMarketKind;
  embedInPane?: boolean;
  headerMarket?: boolean;
}) {
  const paneSearch = useSkillPaneSearch();
  const [view, setView] = useState<MarketCatalogView | null>(null);
  const [error, setError] = useState<string | null>(null);
  const [statusMsg, setStatusMsg] = useState<string | null>(null);
  const [query, setQuery] = useState("");
  const [kind, setKind] = useState<KindFilter>(kindFilter ?? "all");
  const [stateFilter, setStateFilter] = useState<StateFilter>("all");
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
  const effectiveQuery = headerMarket ? paneSearch.query : query;

  const items = useMemo(() => {
    if (!view) return [];
    return view.catalogItems.filter((it) => {
      if (it.install.discoverHint) return false;
      if (effectiveKind !== "all" && it.kind !== effectiveKind) return false;
      if (headerMarket && it.state !== "not_installed") return false;
      if (!headerMarket && stateFilter === "not_installed" && it.state !== "not_installed")
        return false;
      if (
        !headerMarket &&
        stateFilter === "installed" &&
        it.state !== "installed_disabled" &&
        it.state !== "local_present" &&
        it.state !== "update_available"
      )
        return false;
      if (!headerMarket && stateFilter === "enabled" && it.state !== "installed_enabled")
        return false;
      return skillTextMatches(effectiveQuery, [
        it.name,
        it.summary,
        it.id,
        ...it.tags,
      ]);
    });
  }, [view, effectiveQuery, effectiveKind, stateFilter, headerMarket]);

  const localOnly = headerMarket
    ? []
    : (view?.localOnly ?? []).filter((row) =>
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
      if (enable && item.kind === "mcp" && String(e).includes("mcp_missing_env")) {
        onManage("mcp", item.local.id);
      }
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
  const searchLabel = kindFilter
    ? `搜索${kindFilter === "mcp" ? " MCP" : " Skill"}…`
    : "搜索能力…";
  const queryActive = effectiveQuery.trim().length > 0;
  const emptyCatalog =
    headerMarket && !queryActive
      ? kindFilter === "mcp"
        ? "目录里没有可安装的 MCP。"
        : "目录里没有可安装的技能。"
      : null;

  return (
    <div
      className={cn(headerMarket ? "flex flex-col gap-3" : uiCard)}
      data-testid="market-section"
    >
      {headerMarket ? null : (
        <>
          <p className={cardTitle}>{title}</p>
          <p className={hintLine}>{blurb}</p>
        </>
      )}
      <InlineAlert>{error}</InlineAlert>
      <InlineAlert tone="status">{statusMsg}</InlineAlert>

      {headerMarket ? null : (
        <div className="mb-3 flex flex-wrap items-center gap-2">
          <Input
            size="md"
            className="min-w-[180px] flex-1"
            placeholder={searchLabel}
            value={query}
            onChange={(e) => setQuery(e.target.value)}
            aria-label={kindFilter ? `搜索${kindFilter}` : "搜索能力"}
          />
          <IconButton
            label="刷新目录"
            icon="refresh"
            variant="secondary"
            onClick={() => void reload(true)}
          />
        </div>
      )}

      {headerMarket ? null : (
        <div className="mb-3 flex flex-wrap items-center gap-2">
          {!kindFilter ? (
            <Segmented
              size="sm"
              aria-label="能力类型"
              value={kind}
              onChange={setKind}
              options={KIND_OPTIONS}
            />
          ) : null}
          <Segmented
            size="sm"
            aria-label="安装状态"
            value={stateFilter}
            onChange={setStateFilter}
            options={STATE_OPTIONS}
          />
        </div>
      )}

      {headerMarket ? null : (
        <p className={`${hintLine} mb-2`}>
          数据源：
          {view?.source === "seed" ? "种子" : view?.source === "cache" ? "缓存" : "网络"}
          {view?.fetchedAt ? ` · ${view.fetchedAt}` : " · 发版内置"}
        </p>
      )}

      {!view ? (
        headerMarket ? (
          <MarketCardSkeletonGrid />
        ) : (
          <p className={hintLine} aria-busy="true">
            加载中…
          </p>
        )
      ) : items.length === 0 ? (
        <div className="flex flex-wrap items-center gap-2 py-2">
          <p className={`${hintLine} m-0`}>
            {emptyCatalog
              ? emptyCatalog
              : headerMarket
                ? kindFilter === "mcp"
                  ? "没有匹配的 MCP。"
                  : "没有匹配的技能。"
                : "没有匹配的能力。"}
          </p>
          {emptyCatalog ? null : (
            <IconButton
              label={headerMarket ? "清除搜索" : "清除筛选"}
              icon="close"
              size="xs"
              onClick={() => {
                if (headerMarket) paneSearch.setQuery("");
                else setQuery("");
                if (!kindFilter) setKind("all");
                setStateFilter("all");
              }}
            />
          )}
        </div>
      ) : headerMarket ? (
        <MarketCardGrid
          items={items}
          busyId={busyId}
          onInstall={onPrimary}
        />
      ) : (
        <VirtualList
          items={items}
          estimateHeight={88}
          threshold={MCP_VIRTUALIZE_THRESHOLD}
          maxHeight={560}
          scrollable={!embedInPane}
          className="my-2"
          itemClassName="mb-2"
          getKey={(it) => it.id}
          data-testid="market-virtual-list"
          renderItem={(it) => {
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
            const meta = [
              it.local ? originLabel(it.local.origin) : null,
              it.state === "update_available" ? "有新版本（卸载后重装）" : null,
            ]
              .filter(Boolean)
              .join(" · ");
            return (
              <AgentRow data-testid="market-row">
                <AgentRowHeader>
                  <AgentRowMain className="flex-col items-stretch gap-1 [&_>_.hint-line]:flex-none [&_>_.hint-line]:whitespace-normal [&_>_.hint-line]:overflow-visible">
                    <AgentRowTitle>
                      <span className={transportBadge}>
                        {it.kind === "mcp" ? "MCP" : "Skill"}
                      </span>
                      <AgentName>{it.name}</AgentName>
                      <Badge variant="status" tone={stateTone(it.state)}>
                        {stateLabel(it.state)}
                      </Badge>
                    </AgentRowTitle>
                    <p className={`${hintLine} m-0`}>{it.summary}</p>
                    {meta ? <p className={`${hintLine} m-0`}>{meta}</p> : null}
                  </AgentRowMain>
                  <AgentRowActions>
                    {label && act ? (
                      <Button
                        variant={actionVariant(act)}
                        size="sm"
                        loading={busyId === it.id}
                        onClick={() => onPrimary(it)}
                      >
                        {label}
                      </Button>
                    ) : null}
                    {it.local ? (
                      <IconButton
                        label="管理"
                        icon="gear"
                        variant="secondary"
                        onClick={() =>
                          onManage(it.kind === "mcp" ? "mcp" : "skill", it.local?.id)
                        }
                      />
                    ) : null}
                  </AgentRowActions>
                </AgentRowHeader>
              </AgentRow>
            );
          }}
        />
      )}

      {localOnly.length > 0 && (
        <details
          className="mt-3"
          open={localOpen}
          onToggle={(e) => setLocalOpen((e.target as HTMLDetailsElement).open)}
        >
          <summary className={`${hintLine} cursor-pointer`}>
            本机另有 {localOnly.length} 项（策展未收录）
          </summary>
          <AgentList className="mt-2">
            {localOnly.map((row) => (
              <LocalRow
                key={`${row.kind}:${row.id}`}
                row={row}
                onManage={onManage}
                reload={() => void reload(false)}
              />
            ))}
          </AgentList>
        </details>
      )}

      <Dialog
        open={!!installFor}
        onClose={() => {
          setInstallFor(null);
          setFieldValues({});
        }}
        title={installFor ? `安装「${installFor.name}」` : "安装"}
        titleId="market-install-title"
        description={
          installFor
            ? `${installFor.kind.toUpperCase()} · ${installFor.publisher} · v${installFor.version}`
            : undefined
        }
        actions={
          installFor ? (
            <>
              <Button
                variant="ghost"
                size="sm"
                onClick={() => {
                  setInstallFor(null);
                  setFieldValues({});
                }}
              >
                取消
              </Button>
              <Button
                variant="primary"
                size="sm"
                loading={busyId === installFor.id}
                disabled={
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
              </Button>
            </>
          ) : null
        }
      >
        {installFor ? (
          <>
            <p className={hintLine}>将写入本机并保持停用，启用前不会调用。</p>
            {(installFor.install.envKeys ?? []).length > 0 ? (
              <p className={hintLine}>
                安装后请到 MCP 页填写环境变量：
                {(installFor.install.envKeys ?? []).join("、")}
              </p>
            ) : null}
            {(installFor.install.requiresUserFields ?? []).map((key, idx) => (
              <Field key={key} label={fieldLabel(key)}>
                <Input
                  size="md"
                  value={fieldValues[key] ?? ""}
                  onChange={(e) =>
                    setFieldValues((prev) => ({ ...prev, [key]: e.target.value }))
                  }
                  placeholder={fieldPlaceholder(key)}
                  autoFocus={idx === 0}
                />
              </Field>
            ))}
            {(installFor.install.transport === "http" ||
              (installFor.risk === "remote" && installFor.kind === "mcp")) ? (
              <InlineAlert>
                该工具可能把对话参数发往外部服务；启用前请确认隐私提示。
              </InlineAlert>
            ) : null}
          </>
        ) : null}
      </Dialog>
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
    <AgentRow>
      <AgentRowHeader>
        <AgentRowMain className="flex-col items-stretch gap-1 [&_>_.hint-line]:flex-none [&_>_.hint-line]:whitespace-normal [&_>_.hint-line]:overflow-visible">
          <AgentRowTitle>
            <span className={transportBadge}>{row.kind === "mcp" ? "MCP" : "Skill"}</span>
            <AgentName>{row.name}</AgentName>
            <Badge variant="status" tone={row.enabled ? "ok" : "neutral"}>
              {row.enabled ? "已启用" : "未启用"}
            </Badge>
          </AgentRowTitle>
          <p className={`${hintLine} m-0`}>
            {originLabel(row.origin)}
            {row.draft ? " · 草稿" : ""}
          </p>
        </AgentRowMain>
        <AgentRowActions>
          {!readonly ? (
            <Button
              variant={row.enabled ? "danger" : "primary"}
              size="sm"
              loading={busy}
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
            </Button>
          ) : null}
          {readonly ? (
            <Button
              variant="secondary"
              size="sm"
              onClick={() => onManage(row.kind === "mcp" ? "mcp" : "skill", row.id)}
            >
              说明
            </Button>
          ) : (
            <IconButton
              label="管理"
              icon="gear"
              variant="secondary"
              onClick={() => onManage(row.kind === "mcp" ? "mcp" : "skill", row.id)}
            />
          )}
        </AgentRowActions>
      </AgentRowHeader>
    </AgentRow>
  );
}
