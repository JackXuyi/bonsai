"use client";

import type { HTMLAttributes } from "react";
import { cn } from "@/lib/cn";

export type BadgeTone = "neutral" | "accent" | "ok" | "warn" | "danger";

export interface BadgeProps extends HTMLAttributes<HTMLSpanElement> {
  tone?: BadgeTone;
}

export function Badge({ className, tone = "neutral", ...rest }: BadgeProps) {
  return (
    <span
      className={cn(
        "ui-badge",
        tone === "accent" && "ui-badge-accent",
        tone === "ok" && "ui-badge-ok",
        tone === "warn" && "ui-badge-warn",
        tone === "danger" && "ui-badge-danger",
        className
      )}
      {...rest}
    />
  );
}
