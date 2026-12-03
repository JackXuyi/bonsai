"use client";

import type { HTMLAttributes, ReactNode } from "react";
import { cn } from "@/lib/cn";

export interface AgentListProps extends HTMLAttributes<HTMLDivElement> {
  children: ReactNode;
}

export function AgentList({ className, ...rest }: AgentListProps) {
  return <div className={cn("agent-list", className)} {...rest} />;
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
      className={cn("agent-row", className)}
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
  return <div className={cn("agent-row-main", className)} {...rest} />;
}

export interface AgentRowActionsProps extends HTMLAttributes<HTMLDivElement> {
  children: ReactNode;
}

export function AgentRowActions({ className, ...rest }: AgentRowActionsProps) {
  return <div className={cn("agent-row-actions", className)} {...rest} />;
}

export interface AgentNameProps extends HTMLAttributes<HTMLSpanElement> {
  children: ReactNode;
}

export function AgentName({ className, ...rest }: AgentNameProps) {
  return <span className={cn("agent-name", className)} {...rest} />;
}
