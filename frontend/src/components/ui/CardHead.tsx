"use client";

import type { HTMLAttributes, ReactNode } from "react";
import { cn } from "@/lib/cn";

export interface CardHeadProps
  extends Omit<HTMLAttributes<HTMLDivElement>, "title"> {
  title?: ReactNode;
  sub?: ReactNode;
  /** 右侧操作区（总开关、刷新按钮等） */
  action?: ReactNode;
}

/** 设置/工具卡顶栏：标题 + 副文案 + 可选操作。 */
export function CardHead({
  title,
  sub,
  action,
  className,
  children,
  ...rest
}: CardHeadProps) {
  const hasCopy = title != null || sub != null;
  return (
    <div
      className={cn("flex items-start justify-between gap-2", className)}
      {...rest}
    >
      {hasCopy ? (
        <div className="min-w-0">
          {title != null ? (
            <p className="m-0 text-[11.5px] font-semibold text-ink">{title}</p>
          ) : null}
          {sub != null ? (
            <p className="m-0 mt-px text-[9.5px] text-faint">{sub}</p>
          ) : null}
        </div>
      ) : null}
      {action}
      {children}
    </div>
  );
}
