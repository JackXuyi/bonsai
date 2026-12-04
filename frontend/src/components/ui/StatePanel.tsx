"use client";

import type { ReactNode } from "react";
import { cn } from "@/lib/cn";
import { Button } from "./Button";

export type StatePanelKind = "loading" | "empty" | "error";

export interface StatePanelProps {
  kind: StatePanelKind;
  title: string;
  description?: string;
  actionLabel?: string;
  onAction?: () => void;
  className?: string;
  children?: ReactNode;
}

export function StatePanel({
  kind,
  title,
  description,
  actionLabel,
  onAction,
  className,
  children,
}: StatePanelProps) {
  return (
    <div
      className={cn(
        "flex flex-col items-start gap-3 px-4 py-5 border border-dashed border-line rounded-[8px] bg-[color-mix(in_srgb,var(--card)_78%,var(--bg))]",
        kind === "error" &&
          "border-solid border-[color-mix(in_srgb,var(--danger)_28%,var(--line))] bg-[color-mix(in_srgb,var(--danger)_6%,var(--card))]",
        className
      )}
      role={kind === "error" ? "alert" : "status"}
      aria-busy={kind === "loading" || undefined}
    >
      {kind === "loading" ? (
        <div
          className="flex flex-col gap-2 w-[min(100%,280px)]"
          aria-hidden="true"
        >
          {[68, 92, 48].map((w) => (
            <span
              key={w}
              className="block h-2 rounded-[4px] bg-[linear-gradient(90deg,var(--bg-sunk)_0%,color-mix(in_srgb,var(--card)_70%,var(--bg-sunk))_50%,var(--bg-sunk)_100%)] bg-[length:200%_100%] animate-ui-shimmer motion-reduce:animate-none"
              style={{ width: `${w}%` }}
            />
          ))}
        </div>
      ) : null}
      <div className="flex flex-col gap-1">
        <p className="m-0 text-sm font-semibold text-ink">{title}</p>
        {description ? (
          <p className="m-0 text-xs leading-relaxed text-muted max-w-[42ch]">
            {description}
          </p>
        ) : null}
      </div>
      {children}
      {actionLabel && onAction ? (
        <Button
          size="sm"
          variant={kind === "error" ? "primary" : "secondary"}
          onClick={onAction}
        >
          {actionLabel}
        </Button>
      ) : null}
    </div>
  );
}
