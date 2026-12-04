"use client";

import type { InputHTMLAttributes, ReactNode } from "react";
import { cn } from "@/lib/cn";

export type ToggleVariant = "default" | "master";

export interface ToggleProps
  extends Omit<
    InputHTMLAttributes<HTMLInputElement>,
    "type" | "checked" | "onChange" | "size"
  > {
  checked: boolean;
  onCheckedChange: (checked: boolean) => void;
  /** master = 卡片顶栏总开关；default = 行内或带文案开关 */
  variant?: ToggleVariant;
  /** 可见文案（.master-label） */
  label?: ReactNode;
  /** 仅读屏文案 */
  srLabel?: string;
  className?: string;
  /** 透传到 input，便于测试定位 */
  "data-testid"?: string;
}

/**
 * 产品内开关：复用 .tgl / .track / .knob。
 * 有 label 或 master 时用 <label>；行内嵌入时用 <span>。
 */
export function Toggle({
  checked,
  onCheckedChange,
  disabled,
  variant = "default",
  label,
  srLabel,
  className,
  title,
  id,
  ...rest
}: ToggleProps) {
  const isMaster = variant === "master";
  const asLabel = isMaster || label != null;
  const classes = cn("tgl", isMaster && "tgl-master", className);

  const control = (
    <>
      {label != null ? <span className="master-label">{label}</span> : null}
      <input
        id={id}
        type="checkbox"
        checked={checked}
        disabled={disabled}
        onChange={(e) => onCheckedChange(e.target.checked)}
        {...rest}
      />
      <span className="track">
        <span className="knob" />
      </span>
      {srLabel ? <span className="sr-only">{srLabel}</span> : null}
    </>
  );

  if (asLabel) {
    return (
      <label className={classes} title={title}>
        {control}
      </label>
    );
  }

  return (
    <span className={classes} title={title}>
      {control}
    </span>
  );
}
