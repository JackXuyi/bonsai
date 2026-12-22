"use client";

// Skill 管理卡（spec-s6 §2）+ 自动提取草稿（plan-skill-auto-extract M2）。
// 流程：候选 → 抽成未启用草稿 → 预览检查流程 → 再决定启用。
import { useCallback, useEffect, useState } from "react";
import { AgentSectionHead } from "@/components/agent/AgentSectionHead";
import {
  SkillCandidateGrid,
  SkillPackGrid,
} from "@/components/agent/SkillCard";
import { Button } from "@/components/ui/Button";
import { IconButton } from "@/components/ui/IconButton";
import { OpIcon } from "@/components/ui/OpIcons";
import { InlineAlert } from "@/components/ui/InlineAlert";
import {
  humanizeAgentError,
  skillAutoCandidates,
  skillAutoDismiss,
  skillAutoGetEnabled,
  skillAutoHistory,
  skillAutoPruneDrafts,
  skillAutoSetEnabled,
  skillExtractNow,
  skillList,
  skillRemove,
  skillToggle,
} from "@/lib/commands";
import type { SkillAutoCandidate, SkillView } from "@/lib/types";
import { SkillAddDialog } from "./SkillAddDialog";
import { SkillPreviewDialog } from "./SkillPreviewDialog";
import { cn } from "@/lib/cn";
import { uiCard, hintLine } from "@/lib/uiText";
import {
  skillTextMatches,
  useSkillPaneSearch,
} from "@/components/settings/skillPaneSearch";

export function SkillSection({
  highlightId = null,
  embedded = false,
  pane = "all",
}: {
  highlightId?: string | null;
  embedded?: boolean;
  /** all=原样；library/enabled/installed/inbox 供设置页头 tab 单挂 */
  pane?: "all" | "library" | "enabled" | "installed" | "inbox";
}) {
  const { query, setQuery } = useSkillPaneSearch();
  const showInbox = pane === "all" || pane === "inbox";
  const showLibrary =
    pane === "all" || pane === "library" || pane === "enabled" || pane === "installed";
  const showAdd = pane === "all" || pane === "library" || pane === "installed";
  const [rows, setRows] = useState<SkillView[]>([]);
  const [cands, setCands] = useState<SkillAutoCandidate[]>([]);
  const [autoOn, setAutoOn] = useState(false);
  const [error, setError] = useState<string | null>(null);
  const [busyId, setBusyId] = useState<string | null>(null);
  const [extracting, setExtracting] = useState<string | null>(null);
  const [pruning, setPruning] = useState(false);
  const [history, setHistory] = useState<SkillAutoCandidate[] | null>(null);
  const [scanning, setScanning] = useState(false);
  const [previewId, setPreviewId] = useState<string | null>(null);
  const [addOpen, setAddOpen] = useState(false);

  const refresh = useCallback(async () => {
    try {
      const [list, enabled, pending] = await Promise.all([
        skillList(),
        skillAutoGetEnabled(),
        skillAutoCandidates(),
      ]);
      setRows(list);
      setAutoOn(enabled);
      setCands(pending);
      setError(null);
    } catch (e) {
      setError(humanizeAgentError(e));
    }
  }, []);

  useEffect(() => {
    void refresh();
  }, [refresh]);

  async function toggle(id: string, enable: boolean) {
    setBusyId(id);
    try {
      await skillToggle(id, enable);
      setError(null);
      await refresh();
      if (enable && previewId === id) {
        setPreviewId(null);
      }
    } catch (e) {
      setError(humanizeAgentError(e));
    } finally {
      setBusyId(null);
    }
  }

  async function setAuto(next: boolean) {
    try {
      await skillAutoSetEnabled(next);
      setAutoOn(next);
      setError(null);
    } catch (e) {
      setError(humanizeAgentError(e));
    }
  }

  async function extract(taskId: string): Promise<boolean> {
    setExtracting(taskId);
    try {
      const res = await skillExtractNow(taskId);
      setHistory((rows) => rows?.filter((c) => c.taskId !== taskId) ?? null);
      if (res?.skipped) {
        setError(`未成包：${res.reason || "这次任务不适合做成技能"}`);
        await refresh();
        return true;
      }
      await refresh();
      if (res?.id) {
        setError(null);
        setPreviewId(res.id);
      }
      return true;
    } catch (e) {
      setError(humanizeAgentError(e));
      return false;
    } finally {
      setExtracting(null);
    }
  }

  async function scanHistory() {
    setScanning(true);
    try {
      setHistory(await skillAutoHistory());
      setError(null);
    } catch (e) {
      setError(humanizeAgentError(e));
    } finally {
      setScanning(false);
    }
  }

  async function pruneDrafts() {
    setPruning(true);
    try {
      await skillAutoPruneDrafts();
      setError(null);
      await refresh();
    } catch (e) {
      setError(humanizeAgentError(e));
    } finally {
      setPruning(false);
    }
  }

  const enabledCount = rows.filter((r) => r.enabled).length;
  const drafts = rows.filter((r) => r.autoExtracted && !r.enabled);
  const listed = rows.filter((r) => !(r.autoExtracted && !r.enabled));
  const scoped = listed.filter((r) => {
    if (pane === "enabled") return r.enabled;
    if (pane === "installed") return !r.enabled;
    return true;
  });
  const visible = scoped.filter((r) =>
    skillTextMatches(query, [r.name, r.description, r.id])
  );
  const visibleDrafts = drafts.filter((r) =>
    skillTextMatches(query, [r.name, r.description, r.id])
  );
  const visibleCands = cands.filter((c) =>
    skillTextMatches(query, [c.goal, c.reason, c.chainKey, c.taskId])
  );
  const visibleHistory = history?.filter((c) =>
    skillTextMatches(query, [c.goal, c.reason, c.chainKey, c.taskId])
  );
  const searchMiss =
    query.trim().length > 0 &&
    ((showLibrary && visible.length === 0 && scoped.length > 0) ||
      (showInbox &&
        pane === "inbox" &&
        visibleDrafts.length === 0 &&
        visibleCands.length === 0 &&
        (visibleHistory?.length ?? 0) === 0 &&
        (drafts.length > 0 || cands.length > 0 || (history?.length ?? 0) > 0)));
  const staleDrafts = drafts.length;

  return (
    <div
      className={embedded ? "flex flex-col gap-3" : uiCard}
      data-testid="skill-section"
    >
      {showAdd ? (
        <AgentSectionHead
          title={embedded ? undefined : "Skill"}
          actions={
            <Button
              variant="primary"
              size="sm"
              data-testid="skill-add-open"
              onClick={() => setAddOpen(true)}
            >
              <OpIcon name="plus" />
              添加技能
            </Button>
          }
        />
      ) : embedded ? null : (
        <AgentSectionHead title="Skill" />
      )}

      <InlineAlert>{error}</InlineAlert>

      {showInbox ? (
        <div
          className="flex flex-col gap-2 rounded-[10px] border border-solid border-line bg-card px-3.5 py-3"
          data-testid="skill-auto-toggle"
        >
          <div className="flex flex-wrap items-start justify-between gap-2">
            <div className="min-w-0 flex-1">
              <p className="m-0 text-[13.5px] font-[650] leading-[1.35] tracking-[-0.01em] text-ink">
                自动提取
              </p>
              <p className={cn(hintLine, "m-0 mt-1")}>
                显式说「做成技能」走规则；其余由模型从对话抽象方法论成草稿，预览后再启用（默认关）
              </p>
            </div>
            <div className="flex flex-none flex-wrap items-center justify-end gap-1.5">
              {staleDrafts > 0 ? (
                <IconButton
                  label={`清理过期草稿 (${staleDrafts})`}
                  icon="broom"
                  size="xs"
                  data-testid="skill-auto-prune"
                  loading={pruning}
                  title="删除超过 14 天仍未启用的自动草稿"
                  onClick={() => void pruneDrafts()}
                />
              ) : null}
              <IconButton
                label="从历史提取"
                icon="clock"
                size="xs"
                data-testid="skill-history-open"
                loading={scanning}
                title="扫描近期已完成、还没进待提取队列的任务"
                onClick={() => void scanHistory()}
              />
              <Button
                variant={autoOn ? "danger" : "secondary"}
                size="xs"
                data-testid="skill-auto-enabled"
                onClick={() => void setAuto(!autoOn)}
              >
                {autoOn ? "关闭自动" : "开启自动"}
              </Button>
            </div>
          </div>
        </div>
      ) : null}

      {showInbox && history ? (
        history.length === 0 ? (
          <p className={hintLine} data-testid="skill-history-empty">
            近期完成的任务里没有还能提炼的流程。
          </p>
        ) : (visibleHistory?.length ?? 0) === 0 ? null : (
          <div className="flex flex-col gap-2">
            <p className={hintLine}>近期可提炼的任务</p>
            <SkillCandidateGrid
              testId="skill-history-list"
              items={visibleHistory ?? []}
              extracting={extracting}
              extractTestId={(id) => `skill-history-extract-${id}`}
              onExtract={(id) => void extract(id)}
            />
          </div>
        )
      ) : null}

      {showInbox && visibleCands.length > 0 ? (
        <div className="flex flex-col gap-2">
          <p className={hintLine}>待提取候选 · 成包后先预览流程，再决定启用</p>
          <SkillCandidateGrid
            testId="skill-auto-candidates"
            items={visibleCands}
            extracting={extracting}
            extractTestId={(id) => `skill-extract-${id}`}
            onExtract={(id) => void extract(id)}
            onDismiss={async (taskId) => {
              try {
                await skillAutoDismiss(taskId);
                await refresh();
              } catch (e) {
                setError(humanizeAgentError(e));
              }
            }}
          />
        </div>
      ) : null}

      {showInbox && visibleDrafts.length > 0 ? (
        <div className="flex flex-col gap-2">
          <p className={hintLine}>待审阅草稿 · 先预览流程，再启用</p>
          <SkillPackGrid
            testId="skill-auto-drafts"
            rows={visibleDrafts}
            highlightId={highlightId}
            busyId={busyId}
            onPreview={setPreviewId}
            onToggle={(id, enable) => void toggle(id, enable)}
            onRemove={async (id) => {
              try {
                await skillRemove(id);
                await refresh();
              } catch (e) {
                setError(humanizeAgentError(e));
              }
            }}
          />
        </div>
      ) : null}

      {searchMiss ? (
        <div className="flex flex-wrap items-center gap-2 py-2">
          <p className={cn(hintLine, "m-0")}>没有匹配的技能。</p>
          <IconButton
            label="清除搜索"
            icon="close"
            size="xs"
            onClick={() => setQuery("")}
          />
        </div>
      ) : null}

      {showLibrary ? (
        scoped.length === 0 && (pane !== "all" || drafts.length === 0) ? (
          <p className={hintLine}>
            {pane === "enabled"
              ? "还没有已启用的技能。"
              : pane === "installed"
                ? "没有已安装但未启用的技能。"
                : "点「添加技能」导入文件夹或 zip / 手写 Markdown / 从远端加载，或把包放进应用数据 skills/<id>/。列表实时扫描，无需手动刷新。"}
          </p>
        ) : visible.length > 0 ? (
          <div className="flex flex-col gap-2">
            {pane === "all" && drafts.length > 0 ? (
              <p className={hintLine}>已入库技能</p>
            ) : null}
            <SkillPackGrid
              testId="skill-pack-list"
              rows={visible}
              highlightId={highlightId}
              busyId={busyId}
              onPreview={setPreviewId}
              onToggle={(id, enable) => void toggle(id, enable)}
              onRemove={async (id) => {
                try {
                  await skillRemove(id);
                  await refresh();
                } catch (e) {
                  setError(humanizeAgentError(e));
                }
              }}
            />
          </div>
        ) : null
      ) : null}

      {showInbox &&
      pane === "inbox" &&
      cands.length === 0 &&
      drafts.length === 0 &&
      !history ? (
        <p className={hintLine}>暂无待处理项。可开启自动提取，或从历史扫描。</p>
      ) : null}

      {showLibrary ? (
        <p className={cn(hintLine, "mt-2.5")}>
          已启用 {enabledCount} 个 · 云端对话只注入名称与简介，正文按需
          skill_load；本地模式不加载技能。
        </p>
      ) : null}

      <SkillPreviewDialog
        open={previewId !== null}
        id={previewId}
        enabling={busyId !== null && busyId === previewId}
        onClose={() => setPreviewId(null)}
        onEnable={(id) => toggle(id, true)}
      />
      <SkillAddDialog
        open={addOpen}
        onClose={() => setAddOpen(false)}
        onChanged={() => void refresh()}
      />
    </div>
  );
}
