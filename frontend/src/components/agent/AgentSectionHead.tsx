"use client";

import type { HTMLAttributes, ReactNode } from "react";
import { cn } from "@/lib/cn";

export interface AgentSectionHeadProps
  extends Omit<HTMLAttributes<HTMLDivElement>, "title"> {
  title?: ReactNode;
  actions?: ReactNode;
}

/** MCP / Skill 管理段顶栏：可选标题 + 右侧主操作。 */
export function AgentSectionHead({
  title,
  actions,
  className,
  children,
  ...rest
}: AgentSectionHeadProps) {
  return (
    <div className={cn("agent-section-head", className)} {...rest}>
      {title ? <p className="card-title">{title}</p> : null}
      {actions ? (
        <div className="agent-section-actions">{actions}</div>
      ) : null}
      {children}
    </div>
  );
}
