// 策略行：标签 + 控件 + 可选说明（设置密度；stack=标签在上，适合全宽 Select）。
import type { ReactNode } from "react";
import { cn } from "@/lib/cn";
import { hintLine } from "@/lib/uiText";

export interface PolicyControlRowProps {
  label: string;
  children: ReactNode;
  hint?: ReactNode;
  hintTestId?: string;
  /** 标签在上、控件占满行宽（路径 Select 等） */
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
  return (
    <div className={cn("flex flex-col gap-1.5", className)} data-testid={testId}>
      {stack ? (
        <>
          <span className="text-xs text-ink">{label}</span>
          {children}
        </>
      ) : (
        <div className="flex flex-wrap items-center gap-x-3 gap-y-1.5">
          <span className="shrink-0 text-xs text-ink">{label}</span>
          {children}
        </div>
      )}
      {hint != null && hint !== false ? (
        <p className={cn(hintLine, "m-0")} data-testid={hintTestId}>
          {hint}
        </p>
      ) : null}
    </div>
  );
}
