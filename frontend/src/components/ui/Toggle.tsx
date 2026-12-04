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
  /** 可见文案 */
  label?: ReactNode;
  /** 仅读屏文案 */
  srLabel?: string;
  className?: string;
  /** 透传到 input，便于测试定位 */
  "data-testid"?: string;
}

/**
 * 产品内开关：受控 checked 驱动 track/knob；形态参考 antd Switch。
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
  const classes = cn(
    "relative inline-flex items-center",
    !disabled && "cursor-pointer",
    disabled && "cursor-not-allowed opacity-[0.45]",
    isMaster && "p-0.5 -m-0.5",
    className
  );

  const control = (
    <>
      {label != null ? (
        <span className="mr-2 text-xs text-ink">{label}</span>
      ) : null}
      <input
        id={id}
        type="checkbox"
        className="absolute opacity-0 w-0 h-0"
        checked={checked}
        disabled={disabled}
        onChange={(e) => onCheckedChange(e.target.checked)}
        {...rest}
      />
      <span
        className={cn(
          "relative flex-none w-11 h-6 rounded-pill transition-colors duration-200 motion-reduce:transition-none",
          checked ? "bg-accent" : "bg-[#ddd5c1]"
        )}
        aria-hidden="true"
      >
        <span
          className={cn(
            "absolute top-0.5 left-0.5 w-5 h-5 rounded-full bg-white shadow-[0_1px_3px_rgba(60,50,30,0.28)] transition-transform duration-200 ease-[cubic-bezier(0.34,1.3,0.64,1)] motion-reduce:transition-none",
            checked && "translate-x-5"
          )}
        />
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
