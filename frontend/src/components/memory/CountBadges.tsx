"use client";

// 计数徽章行（spec-m3 §2）：一眼看清「它记住了多少」。
// 有对应区块的徽章做成锚点；工具/日历无独立区，保持只读 pill。
import { cn } from "@/lib/cn";
import type { MemoryCounts } from "@/lib/types";
import { memBadge, memBadgeLink, memBadgeStatic, memBadges, memBadgeValue } from "./classes";

type Badge =
  | { key: string; label: string; value: string | number; href: string }
  | { key: string; label: string; value: string | number; title?: string };

export function CountBadges({ counts }: { counts: MemoryCounts }) {
  const accuracy =
    counts.predictionsTotal === 0
      ? "还没有预测"
      : `${counts.predictionsHit}/${counts.predictionsTotal}`;

  const badges: Badge[] = [
    { key: "events", label: "事件", value: counts.events, href: "#mem-events" },
    { key: "facts", label: "事实", value: counts.facts, href: "#mem-facts" },
    {
      key: "preferences",
      label: "偏好",
      value: counts.preferences,
      href: "#mem-preferences",
    },
    {
      key: "boundaries",
      label: "边界",
      value: counts.boundaries,
      href: "#mem-boundaries",
    },
    {
      key: "predictions",
      label: "预测命中",
      value: accuracy,
      href: "#mem-prediction",
    },
    { key: "toolCalls", label: "工具调用", value: counts.toolCalls },
    {
      key: "calendarCache",
      label: "日历缓存",
      value: counts.calendarCache,
      title: "日程缓存是纯缓存，随时可清",
    },
  ];

  return (
    <div className={memBadges}>
      {badges.map((b) =>
        "href" in b ? (
          <a key={b.key} className={cn(memBadge, memBadgeLink)} href={b.href}>
            {b.label} <b className={memBadgeValue}>{b.value}</b>
          </a>
        ) : (
          <span
            key={b.key}
            className={cn(memBadge, memBadgeStatic)}
            title={"title" in b ? b.title : undefined}
          >
            {b.label} <b className={memBadgeValue}>{b.value}</b>
          </span>
        )
      )}
    </div>
  );
}
