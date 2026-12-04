"use client";

import type { HTMLAttributes, ReactNode } from "react";
import { cn } from "@/lib/cn";

export interface AgentListProps extends HTMLAttributes<HTMLDivElement> {
  children: ReactNode;
}

export function AgentList({ className, ...rest }: AgentListProps) {
  return (
    <div
      className={cn("flex flex-col gap-1.5 my-2", className)}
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
        "flex flex-col gap-1 px-2.5 py-2 border border-line rounded-sm min-w-0 overflow-hidden",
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

export interface AgentRowMainProps extends HTMLAttributes<HTMLDivElement> {
  children: ReactNode;
}

export function AgentRowMain({ className, ...rest }: AgentRowMainProps) {
  return (
    <div
      className={cn(
        "flex items-center gap-2 min-w-0 [&_>_.hint-line]:min-w-0 [&_>_.hint-line]:flex-1 [&_>_.hint-line]:overflow-hidden [&_>_.hint-line]:text-ellipsis [&_>_.hint-line]:whitespace-nowrap",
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
      className={cn("flex flex-wrap items-center gap-1.5 [&_button]:flex-none", className)}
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
        "font-semibold min-w-0 flex-[0_1_auto] overflow-hidden text-ellipsis whitespace-nowrap",
        className
      )}
      {...rest}
    />
  );
}
