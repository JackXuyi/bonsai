"use client";

// 日程卡（plan-chat-structured-display v2）：只读；时间 + 标题；日历名弱标签。
import type { AgendaItem } from "@/lib/types";
import { agendaTimeLabel } from "@/lib/displayBlocks";

export interface AgendaCardProps {
  /** 今天 / 明天 / 下一场 / 「关键词」 */
  label: string;
  items: AgendaItem[];
}

const timeBase = "w-[4.5rem] shrink-0 pt-px text-[11px] leading-[1.5] tabular-nums";
const timeRange = `${timeBase} text-muted`;
const timeAllDay = `${timeBase} font-medium text-accent-ink`;

export function AgendaCard({ label, items }: AgendaCardProps) {
  if (items.length === 0) return null;
  return (
    <section
      aria-label={`日程：${label}`}
      data-testid="agenda-card"
      className="min-w-0 rounded-[10px] border border-solid border-line-soft bg-bg px-3 py-2"
    >
      <header className="mb-1.5 flex min-w-0 items-center gap-1.5 text-[11px] leading-none text-muted">
        <span className="shrink-0 font-medium">日程</span>
        <span className="min-w-0 truncate text-faint">· {label}</span>
        <span className="ml-auto shrink-0 tabular-nums text-faint">
          {items.length} 项
        </span>
      </header>
      <ul className="m-0 flex list-none flex-col gap-2 p-0">
        {items.map((item, i) => (
          <li
            key={`${item.title}-${item.start_at}-${i}`}
            data-all-day={item.all_day ? "true" : "false"}
            className="flex min-w-0 items-start gap-2.5"
          >
            <span className={item.all_day ? timeAllDay : timeRange}>
              {agendaTimeLabel(item)}
            </span>
            <div className="min-w-0 flex-1">
              <p className="m-0 break-words text-[12.5px] leading-[1.5] text-ink">
                {item.title || "（无标题）"}
              </p>
              {item.calendar_name ? (
                <span className="mt-0.5 block truncate text-[10.5px] leading-[1.4] text-faint">
                  {item.calendar_name}
                </span>
              ) : null}
            </div>
          </li>
        ))}
      </ul>
    </section>
  );
}
