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
      className={cn("ui-state", `ui-state-${kind}`, className)}
      role={kind === "error" ? "alert" : "status"}
      aria-busy={kind === "loading" || undefined}
    >
      {kind === "loading" ? (
        <div className="ui-state-skeleton" aria-hidden="true">
          <span />
          <span />
          <span />
        </div>
      ) : null}
      <div className="ui-state-copy">
        <p className="ui-state-title">{title}</p>
        {description ? <p className="ui-state-desc">{description}</p> : null}
      </div>
      {children}
      {actionLabel && onAction ? (
        <Button variant={kind === "error" ? "primary" : "secondary"} onClick={onAction}>
          {actionLabel}
        </Button>
      ) : null}
    </div>
  );
}
