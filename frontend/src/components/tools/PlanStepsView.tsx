"use client";

// 计划步骤列表 + 恢复操作（从 PlanProgressCard 抽出，聊天 inline 复用）。
import { useState } from "react";
import { taskReentryChoice, taskResume } from "@/lib/commands";
import { usePlanStore } from "@/lib/stores/planStore";
import type { PlanProgress, PlanStepStatus } from "@/lib/types";
import {
  planBar,
  planBarFill,
  planChip,
  planCount,
  planGoal,
  planHead,
  planResumeBtn,
  planResumeRow,
  planStep,
  planStepAttempts,
  planStepIntent,
  planSteps,
  planStepSeq,
  planTaskState,
} from "./toolsClasses";

const STEP_LABEL: Record<PlanStepStatus, string> = {
  pending: "待办",
  running: "进行中",
  done: "完成",
  failed: "失败",
  skipped: "跳过",
};

const TASK_LABEL: Record<string, string> = {
  running: "进行中",
  done: "已完成",
  failed: "失败",
  canceled: "已取消",
  interrupted: "已中断",
};

export function doneCount(plan: PlanProgress): number {
  return plan.steps.filter((s) => s.status === "done").length;
}

export function taskStatusLabel(status: string): string {
  return TASK_LABEL[status] ?? status;
}

function ProgressBar({ plan }: { plan: PlanProgress }) {
  const total = plan.steps.length;
  const done = doneCount(plan);
  const pct = total === 0 ? 0 : Math.round((done / total) * 100);
  return (
    <div
      className={planBar(plan.status)}
      role="progressbar"
      aria-label="计划进度"
      aria-valuemin={0}
      aria-valuemax={total}
      aria-valuenow={done}
    >
      {/* 动态宽度：进度百分比 */}
      <span className={planBarFill} style={{ width: `${pct}%` }} />
    </div>
  );
}

export function PlanStepsView({
  plan,
  onResumeMessage,
  compact,
}: {
  plan: PlanProgress;
  onResumeMessage?: (msg: string) => void;
  /** 折叠时只显示一行摘要 */
  compact?: boolean;
}) {
  const refresh = usePlanStore((s) => s.refresh);
  const [busy, setBusy] = useState(false);
  const total = plan.steps.length;
  const done = doneCount(plan);

  async function onResume() {
    setBusy(true);
    try {
      const r = await taskResume(plan.id);
      onResumeMessage?.(r.message);
      if (r.outcome !== "ask_user") await refresh();
    } catch (e) {
      onResumeMessage?.(String(e));
    } finally {
      setBusy(false);
    }
  }

  async function onChoice(choice: "retry" | "skip" | "cancel") {
    setBusy(true);
    try {
      const r = await taskReentryChoice(plan.id, choice);
      onResumeMessage?.(r.message);
      await refresh();
    } catch (e) {
      onResumeMessage?.(String(e));
    } finally {
      setBusy(false);
    }
  }

  if (compact) {
    return (
      <div
        className="plan-inline-summary flex flex-wrap items-center gap-2 text-[12.5px]"
        data-testid="plan-inline-summary"
      >
        <span className={planGoal}>{plan.goal || "（未命名计划）"}</span>
        <span className={planCount}>
          {done}/{total}
        </span>
        <span className={planTaskState(plan.status)}>
          {taskStatusLabel(plan.status)}
        </span>
      </div>
    );
  }

  return (
    <>
      <div className={planHead}>
        <p className={planGoal}>{plan.goal || "（未命名计划）"}</p>
        <span className={planTaskState(plan.status)}>
          {taskStatusLabel(plan.status)}
        </span>
      </div>
      <ProgressBar plan={plan} />
      <p className={planCount}>
        {done}/{total} 步
        {plan.cancelReason ? ` · 取消原因：${plan.cancelReason}` : ""}
        {plan.interruptKind ? ` · 中断：${plan.interruptKind}` : ""}
      </p>
      {plan.resumable ? (
        <div className={planResumeRow}>
          <button
            type="button"
            className={planResumeBtn}
            disabled={busy}
            onClick={() => void onResume()}
          >
            {busy ? "准备中…" : "准备恢复"}
          </button>
          <button
            type="button"
            className={planResumeBtn}
            disabled={busy}
            onClick={() => void onChoice("retry")}
          >
            重试本步
          </button>
          <button
            type="button"
            className={planResumeBtn}
            disabled={busy}
            onClick={() => void onChoice("skip")}
          >
            跳过本步
          </button>
          <button
            type="button"
            className={planResumeBtn}
            disabled={busy}
            onClick={() => void onChoice("cancel")}
          >
            取消任务
          </button>
        </div>
      ) : null}
      <ol className={planSteps}>
        {plan.steps.map((step) => (
          <li className={planStep} key={step.seq}>
            <span className={planStepSeq}>{step.seq + 1}</span>
            <span className={planStepIntent}>
              {step.intent || "（无描述）"}
            </span>
            {step.attempts > 1 ? (
              <span className={planStepAttempts}>×{step.attempts}</span>
            ) : null}
            <span className={planChip(step.status)}>
              {STEP_LABEL[step.status]}
            </span>
          </li>
        ))}
      </ol>
    </>
  );
}
