"use client";

import type { InputHTMLAttributes } from "react";
import { cn } from "@/lib/cn";

export type InputSize = "sm" | "md";

export interface InputProps
  extends Omit<InputHTMLAttributes<HTMLInputElement>, "size"> {
  size?: InputSize;
}

// 形态参考 antd Input：细描边、悬停加深、聚焦 accent 环；颜色走语义 token。
const baseClass =
  "block w-full min-w-0 border border-line rounded-[6px] bg-card text-ink font-[inherit] leading-tight transition-[border-color,box-shadow] duration-150 ease-out hover:enabled:border-accent-ink focus-visible:outline-none focus-visible:border-accent focus-visible:shadow-focus disabled:opacity-[0.45] disabled:cursor-not-allowed disabled:bg-bg-sunk placeholder:text-faint motion-reduce:transition-none";

const sizeClass: Record<InputSize, string> = {
  sm: "h-8 min-h-8 px-2.5 text-xs",
  md: "h-9 min-h-9 px-3 text-sm",
};

/** 设计系统输入框：单一 Input 覆盖 text/password/search 等原生 type。 */
export function Input({
  className,
  size = "md",
  type = "text",
  ...rest
}: InputProps) {
  return (
    <input
      type={type}
      className={cn(baseClass, sizeClass[size], className)}
      {...rest}
    />
  );
}
