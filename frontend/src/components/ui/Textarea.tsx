"use client";

import type { TextareaHTMLAttributes } from "react";
import { cn } from "@/lib/cn";

export interface TextareaProps
  extends TextareaHTMLAttributes<HTMLTextAreaElement> {}

const baseClass =
  "appearance-none block w-full min-w-0 min-h-[96px] box-border resize-y border border-solid border-line rounded-[6px] bg-card text-ink font-[inherit] leading-relaxed px-3 py-2 text-sm transition-[border-color,box-shadow] duration-150 ease-out hover:enabled:border-accent focus-visible:outline-none focus-visible:border-accent focus-visible:shadow-focus disabled:opacity-[0.45] disabled:cursor-not-allowed disabled:bg-bg-sunk placeholder:text-faint motion-reduce:transition-none";

/** 设计系统多行输入：与 Input 配套。 */
export function Textarea({ className, ...rest }: TextareaProps) {
  return <textarea className={cn(baseClass, className)} {...rest} />;
}
