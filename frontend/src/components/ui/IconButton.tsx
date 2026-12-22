"use client";

// 操作按钮：图标为主视觉，文案走 aria-label / title。
import type { ButtonHTMLAttributes } from "react";
import { Button, type ButtonVariant } from "@/components/ui/Button";
import { OpIcon, type OpIconName } from "@/components/ui/OpIcons";
import { cn } from "@/lib/cn";

export interface IconButtonProps
  extends Omit<ButtonHTMLAttributes<HTMLButtonElement>, "children" | "aria-label"> {
  label: string;
  icon: OpIconName;
  variant?: ButtonVariant;
  size?: "sm" | "xs";
  loading?: boolean;
  title?: string;
}

export function IconButton({
  label,
  icon,
  variant = "ghost",
  size = "sm",
  loading = false,
  className,
  disabled,
  type = "button",
  title,
  ...rest
}: IconButtonProps) {
  return (
    <Button
      type={type}
      variant={variant}
      size={size === "xs" ? "iconXs" : "icon"}
      loading={loading}
      disabled={disabled}
      className={cn(
        "[&_svg]:h-3.5 [&_svg]:w-3.5",
        size === "xs" && "[&_svg]:h-3 [&_svg]:w-3",
        className
      )}
      {...rest}
      aria-label={label}
      title={title ?? label}
    >
      {loading ? null : <OpIcon name={icon} />}
    </Button>
  );
}
