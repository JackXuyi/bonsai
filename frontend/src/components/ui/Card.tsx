"use client";

import type { HTMLAttributes, ReactNode } from "react";
import { cn } from "@/lib/cn";

export interface CardProps extends HTMLAttributes<HTMLDivElement> {
  tone?: "default" | "soft" | "emphasis";
}

export function Card({ className, tone = "default", ...rest }: CardProps) {
  return (
    <div
      className={cn(
        "ui-card",
        tone === "soft" && "ui-card-soft",
        tone === "emphasis" && "ui-card-emphasis",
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
    <div className={cn("ui-card-head", className)}>
      <div className="ui-card-head-copy">
        <div className="ui-card-title">{title}</div>
        {description ? <div className="ui-card-desc">{description}</div> : null}
      </div>
      {action ? <div className="ui-card-action">{action}</div> : null}
    </div>
  );
}
