"use client";

import type { InputHTMLAttributes } from "react";
import { cn } from "@/lib/cn";

export type InputSize = "sm" | "md";

export interface InputProps
  extends Omit<InputHTMLAttributes<HTMLInputElement>, "size"> {
  size?: InputSize;
}

const sizeClass: Record<InputSize, string> = {
  sm: "ui-input-sm",
  md: "ui-input-md",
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
      className={cn("ui-input", sizeClass[size], className)}
      {...rest}
    />
  );
}
