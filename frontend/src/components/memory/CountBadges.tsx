"use client";

// 计数徽章行（spec-m3 §2）：一眼看清「它记住了多少」。
import { cn } from "@/lib/cn";
import type { MemoryCounts } from "@/lib/types";

type Badge =
  | { key: string; label: string; value: string | number; href: string }
  | { key: string; label: string; value: string | number; title?: string };

const badgeClass =
  "inline-flex items-baseline gap-1 px-2.5 py-1 border border-line rounded-pill bg-bg-sunk text-xs leading-snug text-muted whitespace-nowrap no-underline";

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
    <div className="flex flex-wrap gap-1.5">
      {badges.map((b) =>
        "href" in b ? (
          <a
            key={b.key}
            className={cn(
              "mem-badge",
              badgeClass,
              "cursor-pointer transition-[border-color,background,color] duration-150 hover:border-[rgba(76,140,43,0.35)] hover:text-ink focus-visible:outline focus-visible:outline-2 focus-visible:outline-accent-ink focus-visible:outline-offset-2"
            )}
            href={b.href}
          >
            {b.label}{" "}
            <b className="text-ink font-semibold tabular-nums">{b.value}</b>
          </a>
        ) : (
          <span
            key={b.key}
            className={cn("mem-badge mem-badge-static", badgeClass, "cursor-default")}
            title={"title" in b ? b.title : undefined}
          >
            {b.label}{" "}
            <b className="text-ink font-semibold tabular-nums">{b.value}</b>
          </span>
        )
      )}
    </div>
  );
}
