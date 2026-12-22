"use client";

import type { ButtonHTMLAttributes } from "react";
import { cn } from "@/lib/cn";

export type ButtonVariant = "primary" | "secondary" | "ghost" | "danger";
export type ButtonSize = "xs" | "sm" | "md" | "lg" | "icon" | "iconXs" | "auto";

export interface ButtonProps extends ButtonHTMLAttributes<HTMLButtonElement> {
  variant?: ButtonVariant;
  size?: ButtonSize;
  loading?: boolean;
}

// 严格对齐 antd Button 形态（保留语义色）：
// - 圆角 6px（非胶囊）
// - middle 高 32px / small 24px / large 40px
// - 字重 400；靠描边 + 底色区分变体
// - 悬停加深描边；聚焦 2px wash 环
// preflight 关闭时必须显式 border-solid，否则 width 有了但 style 仍是 none，描边看不见。
const baseClass =
  "inline-flex shrink-0 items-center justify-center gap-1.5 box-border border border-solid rounded-[6px] text-sm font-normal leading-none cursor-pointer select-none transition-[background,border-color,color,box-shadow] duration-150 ease-out focus-visible:outline-none focus-visible:border-accent focus-visible:shadow-focus disabled:cursor-not-allowed motion-reduce:transition-none";

const variantClass: Record<ButtonVariant, string> = {
  // disabled：wash + accent-ink，避免白字叠浅色 accent 在禁用态几乎看不见
  primary:
    "border-accent bg-accent text-white hover:enabled:border-accent-ink hover:enabled:bg-accent-ink disabled:border-[color-mix(in_srgb,var(--accent)_40%,var(--line))] disabled:bg-accent-wash disabled:text-accent-ink",
  secondary:
    "bg-card border-line text-ink hover:enabled:border-accent hover:enabled:text-accent-ink disabled:opacity-[0.45]",
  ghost:
    "border-transparent bg-transparent text-ink hover:enabled:bg-accent-wash hover:enabled:text-accent-ink disabled:opacity-[0.45]",
  danger:
    "bg-card border-[color-mix(in_srgb,var(--danger)_45%,var(--line))] text-danger hover:enabled:border-danger hover:enabled:bg-[color-mix(in_srgb,var(--danger)_8%,var(--card))] disabled:opacity-[0.45]",
};

const sizeClass: Record<ButtonSize, string> = {
  /** antd small */
  xs: "h-6 min-h-6 px-2 text-xs",
  /** antd middle */
  sm: "h-8 min-h-8 px-3 text-sm",
  /** antd middle（同 sm，兼容旧调用） */
  md: "h-8 min-h-8 px-4 text-sm",
  /** antd large */
  lg: "h-10 min-h-10 px-5 text-md",
  icon: "h-8 w-8 min-h-8 min-w-8 px-0",
  /** 卡片行内图标，对齐 xs 高度 */
  iconXs: "h-6 w-6 min-h-6 min-w-6 px-0",
  /** 内容型选择卡（皮肤预览等）：高度随内容，圆角仍 6px */
  auto: "h-auto min-h-8 px-3 py-2 text-sm",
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
      className={cn(
        baseClass,
        variantClass[variant],
        sizeClass[size],
        // auto 是皮肤卡等复合内容，允许内部折行；其余按钮文案不折行，避免 CJK 在 flex 里被压成一字宽。
        size !== "auto" && "whitespace-nowrap",
        className
      )}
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
