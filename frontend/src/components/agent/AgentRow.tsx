"use client";

import type { HTMLAttributes, ReactNode } from "react";
import { cn } from "@/lib/cn";

export interface AgentListProps extends HTMLAttributes<HTMLDivElement> {
  children: ReactNode;
}

export function AgentList({ className, ...rest }: AgentListProps) {
  return (
    <div
      className={cn("flex flex-col gap-2 my-2", className)}
      {...rest}
    />
  );
}

export interface AgentRowProps extends HTMLAttributes<HTMLDivElement> {
  children: ReactNode;
  capabilityId?: string;
  highlight?: boolean;
  valid?: boolean;
}

export function AgentRow({
  className,
  capabilityId,
  highlight,
  valid,
  ...rest
}: AgentRowProps) {
  return (
    <div
      className={cn(
        "flex flex-col gap-2 px-3 py-2.5 border border-solid border-line rounded-[6px] bg-card min-w-0 overflow-hidden",
        highlight && "border-accent bg-accent-wash",
        valid === false && "opacity-[0.72]",
        className
      )}
      data-capability-id={capabilityId}
      data-highlight={highlight ? "1" : undefined}
      data-valid={valid === undefined ? undefined : valid ? "true" : "false"}
      {...rest}
    />
  );
}

/** 主信息 + 操作并排的顶栏（目录列表用） */
export function AgentRowHeader({
  className,
  children,
  ...rest
}: HTMLAttributes<HTMLDivElement>) {
  return (
    <div
      className={cn(
        "flex flex-wrap items-start justify-between gap-2 min-w-0",
        className
      )}
      {...rest}
    >
      {children}
    </div>
  );
}

export interface AgentRowMainProps extends HTMLAttributes<HTMLDivElement> {
  children: ReactNode;
}

/** 主信息区：默认横向排徽章/名称/摘要；可嵌 AgentRowTitle 做多行 */
export function AgentRowMain({ className, ...rest }: AgentRowMainProps) {
  return (
    <div
      className={cn(
        "flex min-w-0 flex-1 flex-wrap items-center gap-x-2 gap-y-1 [&_>_.hint-line]:min-w-0 [&_>_.hint-line]:flex-1 [&_>_.hint-line]:overflow-hidden [&_>_.hint-line]:text-ellipsis [&_>_.hint-line]:whitespace-nowrap",
        className
      )}
      {...rest}
    />
  );
}

export interface AgentRowActionsProps extends HTMLAttributes<HTMLDivElement> {
  children: ReactNode;
}

export function AgentRowActions({ className, ...rest }: AgentRowActionsProps) {
  return (
    <div
      className={cn(
        "flex flex-none flex-wrap items-center justify-end gap-1.5 [&_button]:flex-none",
        className
      )}
      {...rest}
    />
  );
}

export interface AgentNameProps extends HTMLAttributes<HTMLSpanElement> {
  children: ReactNode;
}

export function AgentName({ className, ...rest }: AgentNameProps) {
  return (
    <span
      className={cn(
        "min-w-0 flex-[0_1_auto] overflow-hidden text-ellipsis whitespace-nowrap text-sm font-semibold text-ink",
        className
      )}
      {...rest}
    />
  );
}

/** 标题行：徽章 + 名称 + 可选右侧状态 */
export function AgentRowTitle({
  className,
  children,
  ...rest
}: HTMLAttributes<HTMLDivElement>) {
  return (
    <div
      className={cn("flex w-full min-w-0 items-center gap-2", className)}
      {...rest}
    >
      {children}
    </div>
  );
}
