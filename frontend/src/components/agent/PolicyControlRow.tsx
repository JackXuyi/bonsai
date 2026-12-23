// 策略行：左标签 / 右控件（settings 布局权威：docs/zh/design-settings-layout/v1；
// stack=标签在上，仅长表单例外）。
import type { ReactNode } from "react";
import { cn } from "@/lib/cn";
import { hintLine } from "@/lib/uiText";

export interface PolicyControlRowProps {
  label: string;
  children: ReactNode;
  hint?: ReactNode;
  hintTestId?: string;
  /** 标签在上、控件占满行宽（长表单等） */
  stack?: boolean;
  className?: string;
  "data-testid"?: string;
}

export function PolicyControlRow({
  label,
  children,
  hint,
  hintTestId,
  stack = false,
  className,
  "data-testid": testId,
}: PolicyControlRowProps) {
  const hintNode =
    hint != null && hint !== false ? (
      <p className={cn(hintLine, "m-0")} data-testid={hintTestId}>
        {hint}
      </p>
    ) : null;

  if (stack) {
    return (
      <div className={cn("flex flex-col gap-1.5", className)} data-testid={testId}>
        <span className="text-xs text-ink">{label}</span>
        {children}
        {hintNode}
      </div>
    );
  }

  return (
    <div
      className={cn(
        "flex flex-col gap-2 py-1 min-[560px]:flex-row min-[560px]:items-start min-[560px]:justify-between min-[560px]:gap-8",
        className
      )}
      data-testid={testId}
    >
      <div className="flex min-w-0 max-w-xs shrink flex-col gap-1">
        <span className="text-xs text-ink">{label}</span>
        {hintNode}
      </div>
      <div className="flex min-w-0 max-w-md shrink-0 flex-col items-stretch gap-1.5 min-[560px]:items-end">
        {children}
      </div>
    </div>
  );
}
