"use client";

import type { SelectHTMLAttributes } from "react";
import { cn } from "@/lib/cn";

export type SelectSize = "sm" | "md";

export interface SelectOption {
  value: string;
  label: string;
  disabled?: boolean;
}

export interface SelectProps
  extends Omit<SelectHTMLAttributes<HTMLSelectElement>, "size" | "children"> {
  options: SelectOption[];
  size?: SelectSize;
}

const sizeClass: Record<SelectSize, string> = {
  sm: "min-h-8 py-1 pl-2.5 pr-7 text-xs",
  md: "min-h-9 py-1.5 pl-3 pr-8 text-[13px]",
};

/** 设计系统下拉：样式化原生 select，不新增依赖。 */
export function Select({
  className,
  options,
  size = "md",
  disabled,
  ...rest
}: SelectProps) {
  return (
    <span
      className={cn(
        "relative inline-flex min-w-0 w-full",
        disabled && "opacity-[0.55]"
      )}
    >
      <select
        className={cn(
          "appearance-none w-full m-0 border border-line rounded-sm bg-card text-ink font-[inherit] leading-tight cursor-pointer transition-[border-color,box-shadow] duration-150 ease-out hover:enabled:border-accent-ink focus-visible:outline-none focus-visible:border-accent-ink focus-visible:shadow-focus disabled:cursor-not-allowed motion-reduce:transition-none",
          sizeClass[size],
          className
        )}
        disabled={disabled}
        {...rest}
      >
        {options.map((opt) => (
          <option key={opt.value} value={opt.value} disabled={opt.disabled}>
            {opt.label}
          </option>
        ))}
      </select>
      <span
        className={cn(
          "pointer-events-none absolute top-1/2 -translate-y-[65%] w-[0.45rem] h-[0.45rem] border-r-[1.5px] border-b-[1.5px] border-muted rotate-45",
          size === "sm" ? "right-2.5" : "right-3"
        )}
        aria-hidden="true"
      />
    </span>
  );
}
