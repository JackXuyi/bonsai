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
  sm: "h-6 min-h-6 py-0 pl-2 pr-7 text-xs",
  md: "h-8 min-h-8 py-0 pl-3 pr-8 text-sm",
};

/** 设计系统下拉：样式化原生 select，形态参考 antd Select。 */
export function Select({
  className,
  options,
  size = "md",
  disabled,
  ...rest
}: SelectProps) {
  // className 落在外壳：控制整宽（w-full / w-auto），避免内部 w-full 挤扁同行标签。
  return (
    <span
      className={cn(
        "relative inline-flex min-w-0 max-w-full w-full",
        disabled && "opacity-[0.45]",
        className
      )}
    >
      <select
        className={cn(
          "appearance-none w-full m-0 box-border border border-solid border-line rounded-[6px] bg-card text-ink font-[inherit] leading-tight cursor-pointer transition-[border-color,box-shadow] duration-150 ease-out hover:enabled:border-accent focus-visible:outline-none focus-visible:border-accent focus-visible:shadow-focus disabled:cursor-not-allowed disabled:bg-bg-sunk motion-reduce:transition-none",
          sizeClass[size]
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
          "pointer-events-none absolute top-1/2 -translate-y-[45%] w-[0.4rem] h-[0.4rem] border-r-[1.5px] border-b-[1.5px] border-muted rotate-45",
          size === "sm" ? "right-2.5" : "right-3"
        )}
        aria-hidden="true"
      />
    </span>
  );
}
