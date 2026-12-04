"use client";

import type { HTMLAttributes, ReactNode } from "react";
import { cn } from "@/lib/cn";

export interface FieldProps extends HTMLAttributes<HTMLLabelElement> {
  label: ReactNode;
  children: ReactNode;
  /** 非 label 包裹时用 div（例如自定义控件组） */
  asDiv?: boolean;
}

/** 标签 + 控件：设置/能力表单共用。标签密度参考 antd Form.Item。 */
export function Field({
  label,
  children,
  className,
  asDiv = false,
  ...rest
}: FieldProps) {
  // 设置云端表单传 className 含 `.field`（settings.css）；否则用能力表单密度。
  const useSettingsField = Boolean(className && /\bfield\b/.test(className));
  const cls = cn(
    !useSettingsField &&
      "flex flex-col gap-1.5 my-2 text-xs text-ink [&_span:first-child]:text-ink [&_span:first-child]:leading-none",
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
