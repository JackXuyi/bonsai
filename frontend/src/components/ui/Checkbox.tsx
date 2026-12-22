"use client";

import type { InputHTMLAttributes, ReactNode } from "react";
import { cn } from "@/lib/cn";

export interface CheckboxProps
  extends Omit<
    InputHTMLAttributes<HTMLInputElement>,
    "type" | "checked" | "onChange" | "size"
  > {
  checked: boolean;
  onCheckedChange: (checked: boolean) => void;
  /** 可见文案；有文案时整行可点 */
  label?: ReactNode;
  /** 仅读屏文案；列表行已有 aria-label 时可省略 */
  srLabel?: string;
  className?: string;
  /** 透传到 input，便于测试定位 */
  "data-testid"?: string;
}

/**
 * 产品内勾选：原生 checkbox + CSS 态，形态对齐 antd Checkbox（16px、强调色底、白勾）。
 * preflight 关闭，描边必须 border-solid。
 */
export function Checkbox({
  checked,
  onCheckedChange,
  disabled,
  label,
  srLabel,
  className,
  title,
  id,
  ...rest
}: CheckboxProps) {
  const asLabel = label != null;
  const classes = cn(
    "relative inline-flex items-center gap-1.5",
    !disabled && "cursor-pointer",
    disabled && "cursor-not-allowed opacity-[0.45]",
    className
  );

  const control = (
    <>
      <span className="relative inline-grid size-4 flex-none grid-cols-1">
        <input
          id={id}
          type="checkbox"
          className={cn(
            "peer col-start-1 row-start-1 m-0 size-4 appearance-none rounded-[4px] border border-solid border-line bg-card",
            "transition-[border-color,background,box-shadow] duration-150 ease-out",
            "hover:enabled:border-accent checked:border-accent checked:bg-accent",
            "focus-visible:outline-none focus-visible:border-accent focus-visible:shadow-focus",
            "disabled:cursor-not-allowed disabled:bg-bg-sunk",
            "forced-colors:appearance-auto motion-reduce:transition-none"
          )}
          checked={checked}
          disabled={disabled}
          onChange={(e) => {
            if (disabled) return;
            onCheckedChange(e.target.checked);
          }}
          {...rest}
        />
        <svg
          viewBox="0 0 14 14"
          fill="none"
          aria-hidden="true"
          className="pointer-events-none col-start-1 row-start-1 size-3.5 self-center justify-self-center stroke-white opacity-0 peer-checked:opacity-100"
        >
          <path
            d="M3 8L6 11L11 3.5"
            strokeWidth="2"
            strokeLinecap="round"
            strokeLinejoin="round"
          />
        </svg>
      </span>
      {label != null ? label : null}
      {srLabel ? <span className="sr-only">{srLabel}</span> : null}
    </>
  );

  if (asLabel) {
    return (
      <label className={classes} title={title} htmlFor={id}>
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
