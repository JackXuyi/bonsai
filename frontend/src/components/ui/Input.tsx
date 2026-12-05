"use client";

import type { InputHTMLAttributes } from "react";
import { cn } from "@/lib/cn";

export type InputSize = "sm" | "md";

export interface InputProps
  extends Omit<InputHTMLAttributes<HTMLInputElement>, "size"> {
  size?: InputSize;
}

// 严格对齐 antd Input：6px 圆角、1px 描边、悬停/聚焦变强调色，不做胶囊。
// preflight 关闭时必须显式 border-solid；再加 appearance-none 去掉 WebView 原生底边输入样式。
const baseClass =
  "appearance-none block w-full min-w-0 box-border border border-solid border-line rounded-[6px] bg-card text-ink font-[inherit] leading-tight transition-[border-color,box-shadow] duration-150 ease-out hover:enabled:border-accent focus-visible:outline-none focus-visible:border-accent focus-visible:shadow-focus disabled:opacity-[0.45] disabled:cursor-not-allowed disabled:bg-bg-sunk placeholder:text-faint motion-reduce:transition-none";

const sizeClass: Record<InputSize, string> = {
  /** antd small ≈ 24px */
  sm: "h-6 min-h-6 px-2 text-xs",
  /** antd middle = 32px */
  md: "h-8 min-h-8 px-3 text-sm",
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
