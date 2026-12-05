"use client";

import type { HTMLAttributes } from "react";
import { cn } from "@/lib/cn";

export type InlineAlertTone = "error" | "status";

export interface InlineAlertProps extends HTMLAttributes<HTMLParagraphElement> {
  tone?: InlineAlertTone;
}

/** 表单/卡片内联提示：错误用 alert，状态用 status。形态参考 antd Alert 轻量版。 */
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
        "m-0 px-3 py-2 rounded-[6px] text-xs leading-relaxed border border-solid",
        tone === "error"
          ? "text-danger border-[color-mix(in_srgb,var(--danger)_28%,var(--line))] bg-[color-mix(in_srgb,var(--danger)_8%,var(--card))]"
          : "text-muted border-line-soft bg-[color-mix(in_srgb,var(--card)_80%,var(--bg))]",
        className
      )}
      role={tone === "error" ? "alert" : "status"}
      {...rest}
    >
      {children}
    </p>
  );
}
