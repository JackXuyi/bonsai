"use client";

/** Personal Agent S2：办完汇报清单（副作用工具成功项）。 */
import { cn } from "@/lib/cn";

export interface DeliveryReportProps {
  items: { tool: string; line: string }[];
}

export function DeliveryReport({ items }: DeliveryReportProps) {
  if (!items.length) return null;
  return (
    <div
      className={cn(
        "mt-1.5 max-w-[min(88%,640px)] self-start rounded-2xl border border-solid border-line",
        "bg-[color-mix(in_srgb,var(--accent)_5%,var(--card))] px-3 py-2 text-[12px] leading-[1.5] text-ink"
      )}
      role="status"
      data-testid="delivery-report"
      aria-label="办完汇报"
    >
      <p className="mb-1 text-[10.5px] font-semibold tracking-wide text-muted">
        办完汇报
      </p>
      <ul className="m-0 list-none space-y-1 p-0">
        {items.map((it, i) => (
          <li key={`${it.tool}-${i}`} className="flex gap-2">
            <span className="shrink-0 text-muted">{it.tool}</span>
            <span className="min-w-0 break-words">{it.line}</span>
          </li>
        ))}
      </ul>
    </div>
  );
}
