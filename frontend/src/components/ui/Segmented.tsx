"use client";

import type { ReactNode } from "react";
import { cn } from "@/lib/cn";

export type SegmentedSize = "sm" | "md";

export interface SegmentedOption<T extends string> {
  value: T;
  label: ReactNode;
  title?: string;
  disabled?: boolean;
  /** 透传测试 id */
  testId?: string;
}

export interface SegmentedProps<T extends string> {
  options: SegmentedOption<T>[];
  value: T;
  onChange: (value: T) => void;
  size?: SegmentedSize;
  disabled?: boolean;
  className?: string;
  "aria-label"?: string;
}

const sizeClass: Record<SegmentedSize, string> = {
  sm: "h-7 min-h-7 px-2.5 text-xs",
  md: "h-8 min-h-8 px-3 text-sm",
};

/**
 * 形态对齐 antd Segmented：沉底轨道 + 选中块抬起，6px 圆角，不做胶囊。
 */
export function Segmented<T extends string>({
  options,
  value,
  onChange,
  size = "md",
  disabled = false,
  className,
  "aria-label": ariaLabel,
}: SegmentedProps<T>) {
  return (
    <div
      role="radiogroup"
      aria-label={ariaLabel}
      aria-disabled={disabled || undefined}
      className={cn(
        "inline-flex max-w-full flex-wrap gap-0.5 p-0.5 rounded-[6px] border border-solid border-line bg-bg-sunk",
        disabled && "opacity-[0.45]",
        className
      )}
    >
      {options.map((opt) => {
        const selected = opt.value === value;
        const itemDisabled = disabled || !!opt.disabled;
        return (
          <button
            key={opt.value}
            type="button"
            role="radio"
            aria-checked={selected}
            title={opt.title}
            data-testid={opt.testId}
            disabled={itemDisabled}
            className={cn(
              "inline-flex items-center justify-center gap-1.5 border border-solid border-transparent rounded-[6px] font-[inherit] font-normal leading-none cursor-pointer select-none transition-[background,color,box-shadow,border-color] duration-150 ease-out focus-visible:outline-none focus-visible:shadow-focus disabled:cursor-not-allowed motion-reduce:transition-none",
              sizeClass[size],
              selected
                ? "bg-card text-ink shadow-1"
                : "bg-transparent text-muted hover:enabled:text-ink"
            )}
            onClick={() => {
              if (!itemDisabled && opt.value !== value) onChange(opt.value);
            }}
          >
            {opt.label}
          </button>
        );
      })}
    </div>
  );
}
