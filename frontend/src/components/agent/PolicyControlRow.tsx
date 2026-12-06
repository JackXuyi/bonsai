// 策略横排：标签 + 控件 + 可选说明（设置密度，非 Field 竖排）。
import type { ReactNode } from "react";
import { cn } from "@/lib/cn";
import { hintLine } from "@/lib/uiText";

export interface PolicyControlRowProps {
  label: string;
  children: ReactNode;
  hint?: ReactNode;
  hintTestId?: string;
  className?: string;
  "data-testid"?: string;
}

export function PolicyControlRow({
  label,
  children,
  hint,
  hintTestId,
  className,
  "data-testid": testId,
}: PolicyControlRowProps) {
  return (
    <div className={cn("flex flex-col gap-1.5", className)} data-testid={testId}>
      <div className="flex flex-wrap items-center gap-x-3 gap-y-1.5">
        <span className="text-xs text-ink">{label}</span>
        {children}
      </div>
      {hint != null && hint !== false ? (
        <p className={cn(hintLine, "m-0")} data-testid={hintTestId}>
          {hint}
        </p>
      ) : null}
    </div>
  );
}
