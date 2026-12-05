"use client";

import type { HTMLAttributes } from "react";
import { cn } from "@/lib/cn";

export type BadgeTone = "neutral" | "accent" | "ok" | "warn" | "danger";

export interface BadgeProps extends HTMLAttributes<HTMLSpanElement> {
  tone?: BadgeTone;
}

const toneClass: Record<BadgeTone, string> = {
  neutral: "border-line bg-bg-sunk text-muted",
  accent:
    "border-[color-mix(in_srgb,var(--accent)_30%,var(--line))] bg-accent-wash text-accent-ink",
  ok: "border-[color-mix(in_srgb,var(--ok)_30%,var(--line))] bg-[color-mix(in_srgb,var(--ok)_12%,transparent)] text-accent-ink",
  warn: "border-[color-mix(in_srgb,var(--warn)_35%,var(--line))] bg-[color-mix(in_srgb,var(--warn)_12%,transparent)] text-warn",
  danger:
    "border-[color-mix(in_srgb,var(--danger)_35%,var(--line))] bg-[color-mix(in_srgb,var(--danger)_12%,transparent)] text-danger",
};

/** 形态参考 antd Tag：小圆角描边标签，不用胶囊。 */
export function Badge({ className, tone = "neutral", ...rest }: BadgeProps) {
  return (
    <span
      className={cn(
        "inline-flex items-center gap-1 h-[22px] px-2 border border-solid rounded-[4px] text-xs leading-none whitespace-nowrap",
        toneClass[tone],
        className
      )}
      {...rest}
    />
  );
}
