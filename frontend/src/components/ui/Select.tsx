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
  sm: "ui-select-sm",
  md: "ui-select-md",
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
        "ui-select-wrap",
        size === "sm" && "ui-select-wrap-sm",
        disabled && "is-disabled"
      )}
    >
      <select
        className={cn("ui-select", sizeClass[size], className)}
        disabled={disabled}
        {...rest}
      >
        {options.map((opt) => (
          <option key={opt.value} value={opt.value} disabled={opt.disabled}>
            {opt.label}
          </option>
        ))}
      </select>
    </span>
  );
}
