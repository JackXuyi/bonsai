"use client";

import type { ButtonHTMLAttributes } from "react";
import { cn } from "@/lib/cn";

export type ButtonVariant = "primary" | "secondary" | "ghost" | "danger";
export type ButtonSize = "xs" | "sm" | "md" | "lg" | "icon";

export interface ButtonProps extends ButtonHTMLAttributes<HTMLButtonElement> {
  variant?: ButtonVariant;
  size?: ButtonSize;
  loading?: boolean;
}

// 底色 / 边框色 / 字色只放在 variant：cn 不做 tailwind-merge，base 与
// variant 同组 utility 会按 CSS 源顺序互盖（曾导致 primary 白字透明底看不见）。
const baseClass =
  "inline-flex items-center justify-center gap-1.5 min-h-touch border rounded-sm text-sm font-semibold leading-tight cursor-pointer transition-[background,border-color,color,transform,box-shadow] duration-150 ease-out focus-visible:outline-none focus-visible:shadow-focus active:enabled:translate-y-px disabled:opacity-50 disabled:cursor-default disabled:translate-y-0 motion-reduce:transition-none";

const variantClass: Record<ButtonVariant, string> = {
  primary:
    "border-transparent bg-accent text-white shadow-1 hover:enabled:bg-accent-ink",
  secondary:
    "bg-card border-line text-accent-ink hover:enabled:border-accent hover:enabled:bg-accent-wash",
  ghost:
    "border-transparent bg-transparent text-muted hover:enabled:text-ink hover:enabled:bg-line-soft",
  danger:
    "bg-[color-mix(in_srgb,var(--danger)_10%,var(--card))] border-[color-mix(in_srgb,var(--danger)_35%,var(--line))] text-danger hover:enabled:bg-[color-mix(in_srgb,var(--danger)_16%,var(--card))]",
};

const sizeClass: Record<ButtonSize, string> = {
  xs: "min-h-8 px-2.5 text-xs",
  sm: "min-h-9 px-3 text-xs",
  md: "min-h-touch px-3.5",
  lg: "min-h-12 px-[18px] text-md",
  icon: "w-touch min-w-touch px-0",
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
