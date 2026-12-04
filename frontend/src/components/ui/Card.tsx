"use client";

import type { HTMLAttributes, ReactNode } from "react";
import { cn } from "@/lib/cn";

export interface CardProps extends HTMLAttributes<HTMLDivElement> {
  tone?: "default" | "soft" | "emphasis";
}

const toneClass = {
  default: "bg-card shadow-1",
  soft: "bg-[color-mix(in_srgb,var(--card)_70%,var(--bg))] shadow-none",
  emphasis:
    "border-[color-mix(in_srgb,var(--accent)_28%,var(--line))] bg-[color-mix(in_srgb,var(--accent)_5%,var(--card))] shadow-1",
} as const;

export function Card({ className, tone = "default", ...rest }: CardProps) {
  return (
    <div
      className={cn(
        "flex flex-col gap-2.5 px-4 py-3.5 border border-line rounded-lg",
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
    <div className={cn("flex items-start justify-between gap-s3", className)}>
      <div className="min-w-0 flex flex-col gap-0.5">
        <div className="text-sm font-semibold text-ink">{title}</div>
        {description ? (
          <div className="text-xs leading-relaxed text-muted">{description}</div>
        ) : null}
      </div>
      {action ? <div className="flex-none">{action}</div> : null}
    </div>
  );
}
