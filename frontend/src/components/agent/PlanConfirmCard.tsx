"use client";

// Plan 确认卡（plan-task-delivery M3）：按此执行 / 先改计划 / 取消。
import { useEffect, useRef } from "react";
import { parsePlanConfirmSummary } from "@/lib/planConfirm";
import {
  planConfirm,
  planConfirmActions,
  planConfirmGoal,
  planConfirmSteps,
  planConfirmSub,
  planConfirmTitle,
} from "@/components/chat/composerClasses";
import {
  settingsBtn,
  settingsBtnGhost,
} from "@/components/settings/settingsClasses";

export interface PlanConfirmCardProps {
  argsSummary: string;
  leftSecs: number;
  busy: boolean;
  stale: boolean;
  onExecute: () => void;
  onRevise: () => void;
  onCancel: () => void;
  onDismissStale: () => void;
}

export function PlanConfirmCard({
  argsSummary,
  leftSecs,
  busy,
  stale,
  onExecute,
  onRevise,
  onCancel,
  onDismissStale,
}: PlanConfirmCardProps) {
  const execRef = useRef<HTMLButtonElement>(null);
  const preview = parsePlanConfirmSummary(argsSummary);

  useEffect(() => {
    if (!stale) execRef.current?.focus();
  }, [stale, argsSummary]);

  return (
    <div
      className={planConfirm}
      data-testid="plan-confirm-card"
      role="region"
      aria-label="计划确认"
    >
      <p className={planConfirmTitle}>确认执行该计划？</p>
      <p className={planConfirmGoal}>{preview.goal}</p>
      {preview.steps.length > 0 ? (
        <ol className={planConfirmSteps}>
          {preview.steps.map((intent, i) => (
            <li key={`${i}-${intent}`}>{intent}</li>
          ))}
        </ol>
      ) : (
        <p className={planConfirmSub}>共 {preview.stepCount} 步</p>
      )}
      {stale ? (
        <>
          <p className={planConfirmSub}>
            这次确认已过期（1 分钟未回应即视为取消）。
          </p>
          <div className={planConfirmActions}>
            <button
              type="button"
              className={settingsBtnGhost}
              onClick={onDismissStale}
            >
              知道了
            </button>
          </div>
        </>
      ) : (
        <>
          <p className={planConfirmSub} data-testid="plan-confirm-countdown">
            {leftSecs} 秒内不回应视为取消。
          </p>
          <div className={planConfirmActions}>
            <button
              type="button"
              className={settingsBtnGhost}
              disabled={busy}
              onClick={onCancel}
            >
              取消
            </button>
            <button
              type="button"
              className={settingsBtnGhost}
              disabled={busy}
              onClick={onRevise}
            >
              先改计划
            </button>
            <button
              type="button"
              className={settingsBtn}
              ref={execRef}
              disabled={busy}
              onClick={onExecute}
            >
              按此执行
            </button>
          </div>
        </>
      )}
    </div>
  );
}
