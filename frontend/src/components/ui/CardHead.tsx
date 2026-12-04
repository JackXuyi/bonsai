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

/** 设置/工具卡顶栏：标题 + 副文案 + 可选操作，对齐既有 .card-head。 */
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
    <div className={cn("card-head", className)} {...rest}>
      {hasCopy ? (
        <div className="card-titles">
          {title != null ? <p className="card-title">{title}</p> : null}
          {sub != null ? <p className="card-sub">{sub}</p> : null}
        </div>
      ) : null}
      {action}
      {children}
    </div>
  );
}
