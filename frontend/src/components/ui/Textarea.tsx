"use client";

import type { TextareaHTMLAttributes } from "react";
import { cn } from "@/lib/cn";

export interface TextareaProps
  extends TextareaHTMLAttributes<HTMLTextAreaElement> {}

/** 设计系统多行输入：与 Input 配套，样式由 agent-field / 调用方控制。 */
export function Textarea({ className, ...rest }: TextareaProps) {
  return <textarea className={cn("ui-input ui-textarea", className)} {...rest} />;
}
