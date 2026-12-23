"use client";

// Composer 底栏「上下文已用」弹层：占用 % + 估算值 + 分段条 + 系统/工具/消息拆段。
import type { SessionStats } from "@/lib/types";
import {
  contextBreakdown,
  contextMeterSegments,
  contextPctValue,
  formatContextPct,
  formatTokenCount,
  type ContextSegmentKey,
} from "@/lib/sessionStats";
import {
  sessionStatsPopover,
  sessionStatsPopoverRows,
  sessionStatsSegment,
  sessionStatsSwatch,
  sessionUsageHead,
  sessionUsageMeta,
  sessionUsageMeter,
} from "./composerClasses";

export type ContextUsagePopoverProps = {
  id: string;
  stats: SessionStats;
};

const SEGMENT_LABELS: { key: ContextSegmentKey; label: string }[] = [
  { key: "system", label: "系统提示词" },
  { key: "tools", label: "工具定义" },
  { key: "messages", label: "对话消息" },
];

export function ContextUsagePopover({ id, stats }: ContextUsagePopoverProps) {
  const pct = contextPctValue(stats);
  const pctText = formatContextPct(stats);
  const breakdown = contextBreakdown(stats);
  const segments = contextMeterSegments(stats);
  const est = stats.contextEst ?? null;
  const limit = stats.contextUsable ?? stats.contextWindow ?? null;
  const usageText =
    est != null && limit != null
      ? `~${formatTokenCount(est)} / ${formatTokenCount(limit)}`
      : est != null
        ? `~${formatTokenCount(est)}`
        : null;
  const limitTitle =
    stats.contextWindow != null
      ? `本轮可用预算；模型窗口 ${formatTokenCount(stats.contextWindow)}`
      : "本轮可用预算";

  return (
    <div id={id} role="dialog" aria-label="上下文已用" className={sessionStatsPopover}>
      <div className={sessionUsageHead}>
        <span className="text-[12.5px] text-muted">
          上下文已用{" "}
          <span className="font-semibold tabular-nums text-ink">{pctText ?? "—"}</span>
        </span>
        {usageText ? (
          <span className={sessionUsageMeta} title={limitTitle}>
            {usageText}
          </span>
        ) : null}
      </div>
      <div className={sessionUsageMeter} aria-hidden="true">
        {segments.length > 0 ? (
          // 动态宽度：分段占比来自运行时统计，Tailwind 无法穷举。
          segments.map((segment) => (
            <span
              key={segment.key}
              className={sessionStatsSegment(segment.key)}
              style={{ width: `${segment.pct}%` }}
            />
          ))
        ) : (
          // 旧 trace 无拆段：退回单色占用填充。
          <span
            className={sessionStatsSegment("messages")}
            style={{ width: `${pct ?? 0}%` }}
          />
        )}
      </div>
      {breakdown ? (
        <dl className={sessionStatsPopoverRows}>
          {SEGMENT_LABELS.map(({ key, label }) => (
            <div key={key}>
              <dt className="inline-flex items-center gap-1.5">
                <span className={sessionStatsSwatch(key)} aria-hidden="true" />
                {label}
              </dt>
              <dd>~{formatTokenCount(breakdown[key])}</dd>
            </div>
          ))}
        </dl>
      ) : null}
    </div>
  );
}
