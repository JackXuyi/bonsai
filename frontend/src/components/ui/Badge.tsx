"use client";

import type { HTMLAttributes } from "react";
import { cn } from "@/lib/cn";

export type BadgeTone = "neutral" | "accent" | "ok" | "warn" | "danger";
/** tag = 描边标签；status = 色点 + 文案（对齐 antd Badge status，不做成灰按钮） */
export type BadgeVariant = "tag" | "status";

export interface BadgeProps extends HTMLAttributes<HTMLSpanElement> {
  tone?: BadgeTone;
  variant?: BadgeVariant;
}

const tagToneClass: Record<BadgeTone, string> = {
  neutral: "border-line bg-bg-sunk text-muted",
  accent:
    "border-[color-mix(in_srgb,var(--accent)_30%,var(--line))] bg-accent-wash text-accent-ink",
  ok: "border-[color-mix(in_srgb,var(--ok)_30%,var(--line))] bg-[color-mix(in_srgb,var(--ok)_12%,transparent)] text-accent-ink",
  warn: "border-[color-mix(in_srgb,var(--warn)_35%,var(--line))] bg-[color-mix(in_srgb,var(--warn)_12%,transparent)] text-warn",
  danger:
    "border-[color-mix(in_srgb,var(--danger)_35%,var(--line))] bg-[color-mix(in_srgb,var(--danger)_12%,transparent)] text-danger",
};

const statusTextClass: Record<BadgeTone, string> = {
  neutral: "text-muted",
  accent: "text-accent-ink",
  ok: "text-accent-ink",
  warn: "text-warn",
  danger: "text-danger",
};

const statusDotClass: Record<BadgeTone, string> = {
  neutral: "bg-faint",
  accent: "bg-accent",
  ok: "bg-ok",
  warn: "bg-warn",
  danger: "bg-danger",
};

/** 形态参考 antd：Tag 描边标签，或 Badge status 色点文案；不用胶囊。 */
export function Badge({
  className,
  tone = "neutral",
  variant = "tag",
  children,
  ...rest
}: BadgeProps) {
  if (variant === "status") {
    return (
      <span
        className={cn(
          "inline-flex items-center gap-1.5 text-xs leading-none whitespace-nowrap",
          statusTextClass[tone],
          className
        )}
        {...rest}
      >
        <span
          className={cn("h-1.5 w-1.5 flex-none rounded-full", statusDotClass[tone])}
          aria-hidden="true"
        />
        {children}
      </span>
    );
  }

  return (
    <span
      className={cn(
        "inline-flex items-center gap-1 h-[22px] px-2 border border-solid rounded-[4px] text-xs leading-none whitespace-nowrap",
        tagToneClass[tone],
        className
      )}
      {...rest}
    >
      {children}
    </span>
  );
}
