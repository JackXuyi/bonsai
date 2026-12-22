"use client";

// Skill 管理面卡片：本机技能、待审阅草稿、待提取候选共用同一网格。
import { Badge } from "@/components/ui/Badge";
import { Button } from "@/components/ui/Button";
import { IconButton } from "@/components/ui/IconButton";
import { cn } from "@/lib/cn";
import type { SkillAutoCandidate, SkillView } from "@/lib/types";

export const SKILL_CARD_GRID =
  "m-0 grid list-none grid-cols-1 gap-3 p-0 min-[900px]:grid-cols-2 min-[1200px]:grid-cols-3";

const CARD =
  "flex h-full min-w-0 flex-col gap-2 rounded-[10px] border border-solid border-line bg-card px-3.5 py-3";

function rejectReason(code?: string | null): string {
  if (code === "skill_injection") return "试图改写人格边界，已拦截";
  if (code === "skill_too_large") return "超出大小上限";
  return "格式错误";
}

function packSummary(skill: SkillView): string {
  if (!skill.valid) return "拒载";
  if (skill.autoExtracted && !skill.enabled) {
    return ["待审阅", skill.description, ...(skill.autoConstraints ?? []).slice(0, 3)]
      .filter((x) => x && x.trim())
      .join(" · ");
  }
  if (skill.autoExtracted && skill.enabled) {
    return `${skill.description || "自动提取"} · 已用 ${skill.autoUseCount ?? 0} 次`;
  }
  return skill.description;
}

function packStatus(skill: SkillView): { label: string; tone: "ok" | "neutral" | "warn" | "danger" } {
  if (!skill.valid) return { label: "拒载", tone: "danger" };
  if (skill.autoExtracted && !skill.enabled) return { label: "待审阅", tone: "warn" };
  if (skill.enabled) return { label: "已启用", tone: "ok" };
  return { label: "未启用", tone: "neutral" };
}

export interface SkillPackCardProps {
  skill: SkillView;
  highlight?: boolean;
  busy: boolean;
  onPreview: (id: string) => void;
  onToggle: (id: string, enable: boolean) => void;
  onRemove: (id: string) => void;
}

export function SkillPackCard({
  skill,
  highlight = false,
  busy,
  onPreview,
  onToggle,
  onRemove,
}: SkillPackCardProps) {
  const titleId = `skill-card-${skill.id}`;
  const status = packStatus(skill);
  const summary = packSummary(skill);
  const draft = Boolean(skill.autoExtracted && !skill.enabled);

  return (
    <article
      className={cn(
        CARD,
        highlight && "border-accent bg-accent-wash",
        !skill.valid && "opacity-[0.72]",
      )}
      data-testid="skill-card"
      data-capability-id={skill.id}
      data-highlight={highlight ? "1" : undefined}
      data-valid={skill.valid ? "true" : "false"}
      aria-labelledby={titleId}
    >
      <div className="flex items-start justify-between gap-2">
        <h3
          id={titleId}
          className="m-0 min-w-0 flex-1 overflow-hidden text-ellipsis whitespace-nowrap text-[13.5px] font-[650] leading-[1.35] tracking-[-0.01em] text-ink"
        >
          {skill.name}
        </h3>
        <Badge variant="status" tone={status.tone}>
          {status.label}
        </Badge>
      </div>
      <p
        className="m-0 min-h-[2.6em] overflow-hidden text-[12px] leading-[1.45] text-muted [display:-webkit-box] [-webkit-box-orient:vertical] [-webkit-line-clamp:2]"
        title={skill.autoSource ?? undefined}
      >
        {summary}
      </p>
      {skill.valid ? (
        <div className="mt-auto flex flex-wrap items-center justify-end gap-1.5">
          <IconButton
            label="预览"
            icon="eye"
            size="xs"
            variant={draft ? "secondary" : "ghost"}
            disabled={busy}
            data-testid={`skill-preview-${skill.id}`}
            onClick={() => onPreview(skill.id)}
          />
          {draft ? null : (
            <Button
              variant={skill.enabled ? "danger" : "secondary"}
              size="xs"
              disabled={busy}
              onClick={() => onToggle(skill.id, !skill.enabled)}
            >
              {skill.enabled ? "停用" : "启用"}
            </Button>
          )}
          <IconButton
            label={draft ? "丢弃" : "删除"}
            icon="trash"
            size="xs"
            disabled={busy}
            onClick={() => onRemove(skill.id)}
          />
        </div>
      ) : (
        <p className="m-0 mt-auto text-[12px] leading-[1.45] text-danger">
          {rejectReason(skill.errorCode)}
        </p>
      )}
    </article>
  );
}

export interface SkillPackGridProps {
  testId: string;
  rows: SkillView[];
  highlightId?: string | null;
  busyId: string | null;
  onPreview: (id: string) => void;
  onToggle: (id: string, enable: boolean) => void;
  onRemove: (id: string) => void;
}

export function SkillPackGrid({
  testId,
  rows,
  highlightId,
  busyId,
  onPreview,
  onToggle,
  onRemove,
}: SkillPackGridProps) {
  return (
    <ul className={SKILL_CARD_GRID} role="list" data-testid={testId}>
      {rows.map((skill) => (
        <li key={skill.id} className="min-w-0">
          <SkillPackCard
            skill={skill}
            highlight={highlightId === skill.id}
            busy={busyId === skill.id}
            onPreview={onPreview}
            onToggle={onToggle}
            onRemove={onRemove}
          />
        </li>
      ))}
    </ul>
  );
}

export interface SkillCandidateCardProps {
  candidate: SkillAutoCandidate;
  extracting: boolean;
  extractTestId: string;
  onExtract: (taskId: string) => void;
  onDismiss?: (taskId: string) => void;
}

export function SkillCandidateCard({
  candidate,
  extracting,
  extractTestId,
  onExtract,
  onDismiss,
}: SkillCandidateCardProps) {
  const titleId = `skill-cand-${candidate.taskId}`;
  const meta = [candidate.reason, candidate.chainKey].filter(Boolean).join(" · ") || "—";

  return (
    <article className={CARD} data-testid="skill-candidate-card" aria-labelledby={titleId}>
      <h3
        id={titleId}
        className="m-0 min-w-0 overflow-hidden text-ellipsis whitespace-nowrap text-[13.5px] font-[650] leading-[1.35] tracking-[-0.01em] text-ink"
      >
        {candidate.goal || candidate.taskId}
      </h3>
      <p className="m-0 min-h-[2.6em] overflow-hidden break-all text-[12px] leading-[1.45] text-muted [display:-webkit-box] [-webkit-box-orient:vertical] [-webkit-line-clamp:2]">
        {meta}
      </p>
      <div className="mt-auto flex flex-wrap items-center justify-end gap-1.5">
        <Button
          variant="secondary"
          size="xs"
          loading={extracting}
          data-testid={extractTestId}
          onClick={() => onExtract(candidate.taskId)}
        >
          {extracting ? "生成中…" : "抽成草稿"}
        </Button>
        {onDismiss ? (
          <IconButton
            label="丢弃"
            icon="trash"
            size="xs"
            onClick={() => onDismiss(candidate.taskId)}
          />
        ) : null}
      </div>
    </article>
  );
}

export interface SkillCandidateGridProps {
  testId: string;
  items: SkillAutoCandidate[];
  extracting: string | null;
  extractTestId: (taskId: string) => string;
  onExtract: (taskId: string) => void;
  onDismiss?: (taskId: string) => void;
}

export function SkillCandidateGrid({
  testId,
  items,
  extracting,
  extractTestId,
  onExtract,
  onDismiss,
}: SkillCandidateGridProps) {
  return (
    <ul className={SKILL_CARD_GRID} role="list" data-testid={testId}>
      {items.map((candidate) => (
        <li key={candidate.taskId} className="min-w-0">
          <SkillCandidateCard
            candidate={candidate}
            extracting={extracting === candidate.taskId}
            extractTestId={extractTestId(candidate.taskId)}
            onExtract={onExtract}
            onDismiss={onDismiss}
          />
        </li>
      ))}
    </ul>
  );
}
