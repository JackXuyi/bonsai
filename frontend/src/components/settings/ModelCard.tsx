"use client";

// 已装模型卡（spec-m1 §3）：点卡片即切换（无保存按钮）；右键删除（父级确认）。
// 三态：on（使用中）/ testing（spinner）/ 普通。
import { OpIcon } from "@/components/ui/OpIcons";
import { cn } from "@/lib/cn";
import { formatBytes, relativeDay } from "@/lib/format";
import type { CatalogRow, OllamaModelRow } from "@/lib/types";
import { ModelStatusMarks } from "./ModelStatusMarks";
import { modelCardShell } from "./settingsClasses";

interface ModelCardProps {
  row: OllamaModelRow;
  meta?: CatalogRow;
  active: boolean;
  testing: boolean;
  disabled?: boolean;
  onPick: (tag: string) => void;
  onRemove: (tag: string) => void;
}

export function ModelCard({
  row,
  meta,
  active,
  testing,
  disabled,
  onPick,
  onRemove,
}: ModelCardProps) {
  const detail = [
    formatBytes(row.sizeBytes),
    relativeDay(row.modified) || null,
    meta?.note ?? null,
  ]
    .filter(Boolean)
    .join(" · ");

  return (
    <button
      type="button"
      className={cn(
        modelCardShell,
        "relative w-full cursor-pointer text-left font-[inherit] text-ink shadow-none transition-[border-color,background] duration-150",
        "hover:enabled:border-accent",
        "focus-visible:outline-none focus-visible:shadow-focus",
        active && "border-accent bg-accent-wash",
        disabled && "cursor-default opacity-[0.55]",
        "motion-reduce:transition-none",
      )}
      disabled={disabled || testing}
      aria-pressed={active}
      aria-label={`${row.name}${active ? "，使用中" : ""}${testing ? "，测试中" : ""}`}
      data-testid="installed-model-card"
      onClick={() => onPick(row.name)}
      onContextMenu={(e) => {
        e.preventDefault();
        onRemove(row.name);
      }}
      title={detail || "点一下切换 · 右键删除"}
    >
      <span className="flex items-start justify-between gap-2">
        <span className="min-w-0 flex-1 overflow-hidden text-ellipsis whitespace-nowrap text-[13.5px] font-[650] leading-[1.35] tracking-[-0.01em]">
          {row.name}
        </span>
        {testing ? (
          <span
            className="mt-0.5 h-[9px] w-[9px] shrink-0 rounded-full border-2 border-line border-t-accent animate-ui-spin motion-reduce:animate-none"
            aria-label="测试中"
          />
        ) : active ? (
          <span className="shrink-0 text-accent" role="img" aria-label="使用中" title="使用中">
            <OpIcon name="check" />
          </span>
        ) : null}
      </span>
      <span className="mt-auto flex items-center justify-between gap-2">
        <span className="text-[12px] leading-[1.35] text-muted tabular-nums">
          {formatBytes(row.sizeBytes)}
        </span>
        <ModelStatusMarks thinkOk={meta?.thinkOk} ramHint={meta?.ramHint} />
      </span>
    </button>
  );
}
