"use client";

import type { HTMLAttributes, ReactNode } from "react";
import { cn } from "@/lib/cn";

export interface CardProps extends HTMLAttributes<HTMLDivElement> {
  tone?: "default" | "soft" | "emphasis";
}

const toneClass = {
  default: "bg-card",
  soft: "bg-[color-mix(in_srgb,var(--card)_70%,var(--bg))]",
  emphasis:
    "border-[color-mix(in_srgb,var(--accent)_28%,var(--line))] bg-[color-mix(in_srgb,var(--accent)_5%,var(--card))]",
} as const;

/** 形态对齐 antd Card：细描边、8px 圆角，不用大圆角软卡片。 */
export function Card({ className, tone = "default", ...rest }: CardProps) {
  return (
    <div
      className={cn(
        "flex flex-col gap-3 px-4 py-4 border border-solid border-line rounded-[8px] shadow-none",
        toneClass[tone],
        className
      )}
      {...rest}
    />
  );
}

export interface CardHeaderProps {
  title: ReactNode;
  description?: ReactNode;
  action?: ReactNode;
  className?: string;
}

export function CardHeader({ title, description, action, className }: CardHeaderProps) {
  return (
    <div className={cn("flex items-start justify-between gap-3", className)}>
      <div className="min-w-0 flex flex-col gap-1">
        <div className="text-sm font-semibold text-ink leading-tight">{title}</div>
        {description ? (
          <div className="text-xs leading-relaxed text-muted">{description}</div>
        ) : null}
      </div>
      {action ? <div className="flex-none">{action}</div> : null}
    </div>
  );
}
