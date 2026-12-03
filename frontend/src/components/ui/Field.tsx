"use client";

import type { HTMLAttributes, ReactNode } from "react";
import { cn } from "@/lib/cn";

export interface FieldProps extends HTMLAttributes<HTMLLabelElement> {
  label: ReactNode;
  children: ReactNode;
  /** 非 label 包裹时用 div（例如自定义控件组） */
  asDiv?: boolean;
}

/** 标签 + 控件：设置/能力表单共用。 */
export function Field({
  label,
  children,
  className,
  asDiv = false,
  ...rest
}: FieldProps) {
  // 设置云端表单用 `.field`；能力表单默认 `.agent-field`
  const cls = cn(
    className && /\bfield\b/.test(className) ? undefined : "agent-field",
    className
  );
  if (asDiv) {
    return (
      <div className={cls}>
        <span>{label}</span>
        {children}
      </div>
    );
  }
  return (
    <label className={cls} {...rest}>
      <span>{label}</span>
      {children}
    </label>
  );
}
