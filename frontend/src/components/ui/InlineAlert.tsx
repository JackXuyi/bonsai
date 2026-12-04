"use client";

import type { HTMLAttributes } from "react";
import { cn } from "@/lib/cn";

export type InlineAlertTone = "error" | "status";

export interface InlineAlertProps extends HTMLAttributes<HTMLParagraphElement> {
  tone?: InlineAlertTone;
}

/** 表单/卡片内联提示：错误用 alert，状态用 status。 */
export function InlineAlert({
  className,
  tone = "error",
  children,
  ...rest
}: InlineAlertProps) {
  if (children == null || children === false) return null;
  return (
    <p
      className={cn(
        "m-0 text-xs leading-relaxed",
        tone === "error" ? "text-danger" : "text-muted",
        className
      )}
      role={tone === "error" ? "alert" : "status"}
      {...rest}
    >
      {children}
    </p>
  );
}
