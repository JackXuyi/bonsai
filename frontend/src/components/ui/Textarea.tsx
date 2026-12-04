"use client";

import type { TextareaHTMLAttributes } from "react";
import { cn } from "@/lib/cn";

export interface TextareaProps
  extends TextareaHTMLAttributes<HTMLTextAreaElement> {}

const baseClass =
  "block w-full min-w-0 min-h-[120px] resize-y border border-line rounded-sm bg-card text-ink font-[inherit] leading-tight px-2.5 py-1.5 text-xs focus-visible:outline-none focus-visible:border-accent focus-visible:shadow-focus disabled:opacity-50 disabled:cursor-default";

/** 设计系统多行输入：与 Input 配套。 */
export function Textarea({ className, ...rest }: TextareaProps) {
  return <textarea className={cn(baseClass, className)} {...rest} />;
}
