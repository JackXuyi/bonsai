"use client";

// 最近一次预测（spec-m3 §2）：只读形态——反馈按钮只在对话页出现，
// 记忆页看到的是「它猜了什么、结果如何」，不是让你在这里改判。
import { CardHead } from "@/components/ui/CardHead";
import { cn } from "@/lib/cn";
import type { MemoryPredictionRow } from "@/lib/types";
import { memEmpty, memKind, memRow, memRowMain, memRowMeta, memText, memTs } from "./classes";
import { uiCard } from "@/lib/uiText";

const FEEDBACK_LABEL: Record<string, string> = {
  hit: "猜对了",
  miss: "猜错了",
  shut_up: "让你别烦",
};

const SKIP_LABEL: Record<string, string> = {
  no_candidate: "没找到可猜的",
  busy: "你在开会",
  spoke_today: "今天已经聊过",
  backoff: "这类猜错太多，暂时停",
};

/** 一句话状态：待反馈 / 已反馈 / 没问 + 原因。 */
export function predictionStatus(row: MemoryPredictionRow): string {
  if (row.feedback && FEEDBACK_LABEL[row.feedback]) return FEEDBACK_LABEL[row.feedback];
  if (!row.askedAt) return SKIP_LABEL[row.skipReason ?? ""] ?? "没问";
  return "待反馈（48 小时内有效）";
}

export function PredictionCard({ row }: { row: MemoryPredictionRow | null }) {
  return (
    <div className={uiCard} id="mem-prediction">
      <CardHead title="最近一次预测" sub="预测-验证循环" />
      {row === null ? (
        <p className={memEmpty}>还没有预测。它还在学你的作息。</p>
      ) : (
        <div className={memRow}>
          <div className={memRowMain}>
            <span className={cn(memText, "text-ink")}>「{row.guess}」</span>
            <span className={cn(memTs, row.feedback ? "text-accent-ink" : "text-muted")}>
              {predictionStatus(row)} · {row.date}
            </span>
          </div>
          <div className={memRowMeta}>
            <span className={memKind}>prediction</span>
          </div>
        </div>
      )}
    </div>
  );
}
