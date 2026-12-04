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
    <div
      className={cn(
        "flex flex-wrap items-center justify-between gap-2 mb-2",
        className
      )}
      {...rest}
    >
      {title ? (
        <p className="m-0 text-[11.5px] font-semibold text-ink">{title}</p>
      ) : null}
      {actions ? (
        <div className="ml-auto flex flex-wrap items-center gap-2">{actions}</div>
      ) : null}
      {children}
    </div>
  );
}
