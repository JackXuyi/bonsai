"use client";

import type { ButtonHTMLAttributes } from "react";
import { cn } from "@/lib/cn";

export type ButtonVariant = "primary" | "secondary" | "ghost" | "danger";
export type ButtonSize = "xs" | "sm" | "md" | "lg" | "icon" | "auto";

export interface ButtonProps extends ButtonHTMLAttributes<HTMLButtonElement> {
  variant?: ButtonVariant;
  size?: ButtonSize;
  loading?: boolean;
}

// 形态参考 antd Button：6px 圆角、常规字重、靠描边/底色区分变体。
// 底色 / 边框色 / 字色只放在 variant：cn 不做 tailwind-merge。
const baseClass =
  "inline-flex items-center justify-center gap-1.5 border rounded-[6px] text-sm font-normal leading-none cursor-pointer select-none transition-[background,border-color,color,box-shadow] duration-150 ease-out focus-visible:outline-none focus-visible:shadow-focus disabled:opacity-[0.45] disabled:cursor-not-allowed motion-reduce:transition-none";

const variantClass: Record<ButtonVariant, string> = {
  primary:
    "border-accent bg-accent text-white hover:enabled:border-accent-ink hover:enabled:bg-accent-ink",
  secondary:
    "bg-card border-line text-ink hover:enabled:border-accent hover:enabled:text-accent-ink",
  ghost:
    "border-transparent bg-transparent text-ink hover:enabled:bg-accent-wash hover:enabled:text-accent-ink",
  danger:
    "bg-card border-[color-mix(in_srgb,var(--danger)_45%,var(--line))] text-danger hover:enabled:border-danger hover:enabled:bg-[color-mix(in_srgb,var(--danger)_8%,var(--card))]",
};

const sizeClass: Record<ButtonSize, string> = {
  xs: "h-6 min-h-6 px-2 text-xs",
  sm: "h-8 min-h-8 px-3 text-xs",
  md: "h-9 min-h-9 px-4 text-sm",
  lg: "h-10 min-h-10 px-5 text-md",
  icon: "h-9 w-9 min-h-9 min-w-9 px-0",
  /** 内容型选择卡（皮肤预览等）：高度随内容，最小仍够点按 */
  auto: "h-auto min-h-9 px-3 py-2 text-sm",
};

export function Button({
  className,
  variant = "secondary",
  size = "md",
  loading = false,
  disabled,
  children,
  type = "button",
  ...rest
}: ButtonProps) {
  return (
    <button
      type={type}
      className={cn(baseClass, variantClass[variant], sizeClass[size], className)}
      disabled={disabled || loading}
      aria-busy={loading || undefined}
      {...rest}
    >
      {loading ? (
        <span
          className="h-3 w-3 rounded-full border-2 border-current border-r-transparent animate-ui-spin motion-reduce:animate-none"
          aria-hidden="true"
        />
      ) : null}
      <span className={loading ? "opacity-[0.85]" : undefined}>{children}</span>
    </button>
  );
}
