"use client";

// 完整审计时间线（roadmap P4-2 / G-11）：参数摘要 + 结果状态 + 任务关联 + 分页。
// 数据源复用 tool_call_records（limit ≤200）；前端筛选，不平行造查询。
import Link from "next/link";
import { useCallback, useEffect, useMemo, useRef, useState } from "react";
import { auditLink, remoteBadge, transportBadge } from "@/components/agent/agentChrome";
import { ToolArgsView } from "@/components/agent/ToolArgsView";
import { Button } from "@/components/ui/Button";
import { IconButton } from "@/components/ui/IconButton";
import { Checkbox } from "@/components/ui/Checkbox";
import { Input } from "@/components/ui/Input";
import { Select } from "@/components/ui/Select";
import { toolCallRecords } from "@/lib/commands";
import { settingsHref } from "@/lib/settingsSections";
import type { ToolCallRecord } from "@/lib/types";
import { cn } from "@/lib/cn";
import { uiCard, cardTitle, hintLine, modelError } from "@/lib/uiText";

const OUTCOME_OPTIONS = [
  { value: "all", label: "全部" },
  { value: "ok", label: "成功" },
  { value: "denied", label: "拒绝" },
  { value: "error", label: "错误" },
] as const;

const KIND_OPTIONS = [
  { value: "all", label: "全部" },
  { value: "builtin", label: "内置" },
  { value: "mcp", label: "MCP" },
  { value: "skill", label: "技能" },
  { value: "other", label: "其他" },
] as const;

const PAGE_LIMIT = 200;
const COMPACT_LIMIT = 20;

type OutcomeFilter = "all" | "ok" | "denied" | "error";
type KindFilter = "all" | "mcp" | "skill" | "builtin" | "other";

function outcomeClass(outcome: string): string {
  const tone =
    outcome === "ok" ? "bg-ok" : outcome === "denied" ? "bg-warn" : "bg-danger";
  return cn("h-2 w-2 flex-none rounded-full", tone);
}

function kindOf(tool: string): KindFilter {
  if (tool === "mcp" || tool === "skill" || tool === "builtin") return tool;
  return "other";
}

function formatTs(ts: string): string {
  if (ts.length >= 16) return ts.slice(5, 16).replace("T", " ");
  return ts;
}

export interface AuditTimelineProps {
  /** compact = 运维速览；full = 审计分区完整页。 */
  variant?: "compact" | "full";
  /** URL `?highlight=` 高亮并展开该行。 */
  highlightId?: number | null;
}

export function AuditTimeline({
  variant = "full",
  highlightId = null,
}: AuditTimelineProps) {
  const full = variant === "full";
  const [rows, setRows] = useState<ToolCallRecord[]>([]);
  const [error, setError] = useState<string | null>(null);
  const [open, setOpen] = useState<number | null>(null);
  const [outcome, setOutcome] = useState<OutcomeFilter>("all");
  const [kind, setKind] = useState<KindFilter>("all");
  const [remoteOnly, setRemoteOnly] = useState(false);
  const [query, setQuery] = useState("");
  const [loadingMore, setLoadingMore] = useState(false);
  const [hasMore, setHasMore] = useState(false);
  const highlightRef = useRef<HTMLDivElement | null>(null);

  const refresh = useCallback(async () => {
    try {
      const limit = full ? PAGE_LIMIT : COMPACT_LIMIT;
      const next = await toolCallRecords(limit);
      setRows(next);
      setHasMore(full && next.length >= PAGE_LIMIT);
      setError(null);
    } catch (e) {
      setError(String(e));
    }
  }, [full]);

  useEffect(() => {
    void refresh();
  }, [refresh]);

  useEffect(() => {
    if (highlightId == null) return;
    setOpen(highlightId);
  }, [highlightId]);

  useEffect(() => {
    const el = highlightRef.current;
    if (highlightId == null || !el) return;
    // jsdom 无 scrollIntoView；真机才滚动。
    if (typeof el.scrollIntoView === "function") {
      el.scrollIntoView({ block: "nearest", behavior: "smooth" });
    }
  }, [highlightId, rows]);

  const loadMore = useCallback(async () => {
    if (!full || rows.length === 0 || loadingMore) return;
    const oldest = rows[rows.length - 1]?.id;
    if (oldest == null) return;
    setLoadingMore(true);
    try {
      const more = await toolCallRecords(PAGE_LIMIT, oldest);
      setRows((prev) => {
        const seen = new Set(prev.map((r) => r.id));
        return [...prev, ...more.filter((r) => !seen.has(r.id))];
      });
      setHasMore(more.length >= PAGE_LIMIT);
      setError(null);
    } catch (e) {
      setError(String(e));
    } finally {
      setLoadingMore(false);
    }
  }, [full, rows, loadingMore]);

  const filtered = useMemo(() => {
    if (!full) return rows;
    const q = query.trim().toLowerCase();
    return rows.filter((r) => {
      if (outcome !== "all" && r.outcome !== outcome) return false;
      if (kind !== "all" && kindOf(r.tool) !== kind) return false;
      if (remoteOnly && !r.remote) return false;
      if (q) {
        const hay =
          `${r.tool}:${r.action} ${r.paramsSummary ?? ""} ${r.resultStatus ?? ""} ${r.taskId ?? ""}`.toLowerCase();
        if (!hay.includes(q)) return false;
      }
      return true;
    });
  }, [rows, full, outcome, kind, remoteOnly, query]);

  return (
    <div
      className={uiCard}
      data-testid={full ? "audit-timeline" : "tool-records"}
    >
      <div className="flex items-center justify-between">
        <div>
          <p className={cardTitle}>{full ? "工具调用审计" : "调用记录"}</p>
          {full && (
            <p className={cn(hintLine, "m-0")}>
              全部工具调用时间线 · 参数已脱敏 · 可按页加载更早记录
            </p>
          )}
        </div>
        <IconButton
          label="刷新"
          icon="refresh"
          onClick={() => void refresh()}
        />
      </div>

      {full && (
        <div
          className="mb-1 mt-2 flex flex-wrap items-end gap-x-3 gap-y-2"
          data-testid="audit-filters"
        >
          <label className="flex flex-col gap-0.5 text-sm">
            <span className={hintLine}>结果</span>
            <span className="min-w-[108px]">
              <Select
                size="sm"
                options={[...OUTCOME_OPTIONS]}
                value={outcome}
                onChange={(e) => setOutcome(e.target.value as OutcomeFilter)}
                aria-label="按结果筛选"
              />
            </span>
          </label>
          <label className="flex flex-col gap-0.5 text-sm">
            <span className={hintLine}>来源</span>
            <span className="min-w-[108px]">
              <Select
                size="sm"
                options={[...KIND_OPTIONS]}
                value={kind}
                onChange={(e) => setKind(e.target.value as KindFilter)}
                aria-label="按来源筛选"
              />
            </span>
          </label>
          <Checkbox
            className="pb-1"
            checked={remoteOnly}
            onCheckedChange={setRemoteOnly}
            label={<span className={hintLine}>仅远程</span>}
          />
          <label className="flex min-w-[120px] flex-[1_1_140px] flex-col gap-0.5 text-sm">
            <span className={hintLine}>搜索</span>
            <Input
              size="sm"
              className="min-w-0"
              type="search"
              value={query}
              onChange={(e) => setQuery(e.target.value)}
              placeholder="工具名 / 参数 / 状态 / 任务"
              aria-label="搜索审计记录"
            />
          </label>
        </div>
      )}

      {error && <p className={modelError}>{error}</p>}
      {filtered.length === 0 ? (
        <p className={hintLine}>
          {rows.length === 0
            ? "还没有工具调用。MCP / 内置 / 技能每次被使用都会在这里留痕。"
            : "没有符合筛选条件的记录。"}
        </p>
      ) : (
        <>
          {full && (
            <p className={hintLine} data-testid="audit-count">
              显示 {filtered.length} / {rows.length} 条
              {hasMore ? " · 还有更早记录" : ""}
            </p>
          )}
          <div>
            {filtered.map((r) => {
              const highlighted = highlightId === r.id;
              return (
                <div
                  key={r.id}
                  ref={highlighted ? highlightRef : undefined}
                  data-highlighted={highlighted ? "true" : undefined}
                  className={
                    highlighted
                      ? "rounded-sm outline outline-2 outline-[color-mix(in_srgb,var(--ok)_55%,transparent)]"
                      : undefined
                  }
                >
                  <button
                    type="button"
                    className="flex w-full cursor-pointer items-center gap-2 rounded-sm border-0 bg-transparent px-2 py-1.5 text-left font-[inherit] text-inherit text-sm hover:bg-line-soft"
                    onClick={() => setOpen(open === r.id ? null : r.id)}
                    aria-expanded={open === r.id}
                  >
                    <span className={outcomeClass(r.outcome)} aria-hidden />
                    <span className="whitespace-nowrap text-muted">{formatTs(r.ts)}</span>
                    <span
                      className={transportBadge}
                      data-transport={
                        r.tool === "builtin" ? "builtin" : r.tool === "http" ? "http" : undefined
                      }
                    >
                      {r.tool}
                    </span>
                    <span className="font-semibold">{r.action}</span>
                    {r.remote && <span className={remoteBadge}>remote</span>}
                    <span className={hintLine}>
                      {r.durationMs != null ? `${r.durationMs}ms` : r.outcome}
                    </span>
                  </button>
                  {open === r.id && (
                    <div
                      className="mb-1.5 ml-2.5 break-all whitespace-pre-wrap border-l-2 border-line px-2.5 py-1.5 text-sm"
                      data-testid="audit-row-detail"
                    >
                      {r.paramsSummary && (
                        <div className="audit-args">
                          <p className={hintLine}>参数</p>
                          <ToolArgsView raw={r.paramsSummary} />
                        </div>
                      )}
                      <p>状态：{r.resultStatus ?? r.outcome}</p>
                      {r.taskId && (
                        <p className={hintLine} data-testid="audit-task-id">
                          任务：
                          <Link
                            href={settingsHref("policy", "tiers")}
                            className={auditLink}
                            title="在权限与工具分区查看计划进度"
                          >
                            {r.taskId}
                          </Link>
                        </p>
                      )}
                      {r.promptTrace && (
                        <p className={hintLine}>trace：{r.promptTrace}</p>
                      )}
                      <p className={hintLine}>审计 #{r.id}</p>
                    </div>
                  )}
                </div>
              );
            })}
          </div>
          {full && hasMore && (
            <Button
              variant="ghost"
              size="sm"
              className="mt-2"
              data-testid="audit-load-more"
              loading={loadingMore}
              onClick={() => void loadMore()}
            >
              {loadingMore ? "加载中…" : "加载更早记录"}
            </Button>
          )}
        </>
      )}
    </div>
  );
}
