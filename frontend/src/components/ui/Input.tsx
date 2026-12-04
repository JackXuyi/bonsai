"use client";

import type { InputHTMLAttributes } from "react";
import { cn } from "@/lib/cn";

export type InputSize = "sm" | "md";

export interface InputProps
  extends Omit<InputHTMLAttributes<HTMLInputElement>, "size"> {
  size?: InputSize;
}

const baseClass =
  "block w-full min-w-0 border border-line rounded-sm bg-card text-ink font-[inherit] leading-tight focus-visible:outline-none focus-visible:border-accent focus-visible:shadow-focus disabled:opacity-50 disabled:cursor-default";

const sizeClass: Record<InputSize, string> = {
  sm: "min-h-9 px-2.5 py-1.5 text-xs",
  md: "min-h-touch px-3 py-2 text-sm",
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
