"use client";

// 计划进度卡（管理面）：完整历史在此；进行中也可在对话里看
// （plan-chat-agent-inline 推翻 D6「不进气泡」）。
import { useEffect, useState } from "react";
import { Button } from "@/components/ui/Button";
import { CardHead } from "@/components/ui/CardHead";
import { usePlanStore } from "@/lib/stores/planStore";
import { doneCount, PlanStepsView, taskStatusLabel } from "./PlanStepsView";
import { uiCard } from "@/lib/uiText";
import {
  planHistory,
  planHistoryCount,
  planHistoryGoal,
  planHistoryRow,
  planHistoryToggle,
  planTaskState,
  toolsStatusLine,
} from "./toolsClasses";

export function PlanProgressCard({ active }: { active: boolean }) {
  const current = usePlanStore((s) => s.current);
  const history = usePlanStore((s) => s.history);
  const refresh = usePlanStore((s) => s.refresh);
  const [showHistory, setShowHistory] = useState(false);
  const [resumeMsg, setResumeMsg] = useState<string | null>(null);

  useEffect(() => {
    if (active) void refresh();
  }, [active, refresh]);

  const older = history.filter((p) => p.id !== current?.id);

  return (
    <section className={uiCard}>
      <CardHead
        title="计划进度"
        sub="完整历史在此；进行中也可在对话里看"
      />
      {current ? (
        <PlanStepsView plan={current} onResumeMessage={setResumeMsg} />
      ) : (
        <p className={toolsStatusLine}>
          还没有计划——多步的事（先查再写、先看再改）它会先列个计划
        </p>
      )}
      {resumeMsg ? (
        <p className={toolsStatusLine} role="status">
          {resumeMsg}
        </p>
      ) : null}
      {older.length > 0 ? (
        <>
          <Button
            variant="ghost"
            size="sm"
            className={planHistoryToggle}
            aria-expanded={showHistory}
            onClick={() => setShowHistory((v) => !v)}
          >
            {showHistory ? "收起历史" : `查看历史（${older.length}）`}
          </Button>
          {showHistory ? (
            <ul className={planHistory}>
              {older.map((p) => (
                <li className={planHistoryRow} key={p.id}>
                  <span className={planHistoryGoal}>
                    {p.goal || "（未命名计划）"}
                  </span>
                  <span className={planHistoryCount}>
                    {doneCount(p)}/{p.steps.length}
                  </span>
                  <span className={planTaskState(p.status)}>
                    {taskStatusLabel(p.status)}
                  </span>
                </li>
              ))}
            </ul>
          ) : null}
        </>
      ) : null}
    </section>
  );
}
