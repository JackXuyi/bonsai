"use client";

// 已装模型卡（spec-m1 §3）：点卡片即切换（无保存按钮）；右键删除（父级确认）。
// 三态：on（使用中 ✓）/ testing（spinner）/ 普通。
import { cn } from "@/lib/cn";
import { formatBytes, relativeDay } from "@/lib/format";
import { tagOk, tagRam, tagWarn } from "@/lib/uiText";
import type { CatalogRow, OllamaModelRow } from "@/lib/types";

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
  return (
    <button
      type="button"
      className={cn(
        "relative flex flex-col gap-0.5 px-[9px] py-2 border border-line rounded-sm bg-card text-left font-[inherit] text-ink cursor-pointer transition-[border-color,box-shadow,transform] duration-150",
        "hover:enabled:border-[rgba(76,140,43,0.45)] hover:enabled:-translate-y-px",
        "focus-visible:outline-none focus-visible:shadow-focus",
        active && "border-accent shadow-[0_0_0_1px_var(--accent)_inset]",
        disabled && "opacity-[0.55] cursor-default",
        "motion-reduce:transition-none"
      )}
      disabled={disabled || testing}
      aria-pressed={active}
      onClick={() => onPick(row.name)}
      onContextMenu={(e) => {
        e.preventDefault();
        onRemove(row.name);
      }}
      title="点一下切换 · 右键删除"
    >
      <span
        className={cn(
          "absolute top-[7px] right-2 text-[10px] text-accent transition-opacity duration-150",
          active ? "opacity-100" : "opacity-0"
        )}
        aria-hidden="true"
      >
        ✓
      </span>
      {testing ? (
        <span
          className="absolute top-[7px] right-2 w-[9px] h-[9px] rounded-full border-2 border-line border-t-accent animate-ui-spin motion-reduce:animate-none"
          aria-label="测试中"
        />
      ) : null}
      <span className="text-[11.5px] font-semibold pr-3.5 break-all">{row.name}</span>
      <span className="text-[9.5px] leading-snug text-faint">
        {formatBytes(row.sizeBytes)}
        {relativeDay(row.modified) ? ` · ${relativeDay(row.modified)}` : ""}
        {meta ? ` · ${meta.note}` : ""}
      </span>
      <span className="flex flex-wrap gap-0.5 mt-0.5 min-h-0">
        {active ? <span className={tagOk}>使用中</span> : null}
        {meta?.thinkOk === false ? (
          <span className={tagWarn}>⚠ 思维链不可关</span>
        ) : null}
        {meta?.ramHint ? <span className={tagRam}>{meta.ramHint}</span> : null}
      </span>
    </button>
  );
}
