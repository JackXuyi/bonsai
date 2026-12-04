"use client";

import type { ReactNode } from "react";
import { useEscapeKey } from "@/hooks/useEscapeKey";
import { cn } from "@/lib/cn";

export interface DialogProps {
  open: boolean;
  onClose: () => void;
  title: ReactNode;
  titleId: string;
  description?: ReactNode;
  children?: ReactNode;
  actions?: ReactNode;
  className?: string;
  boxClassName?: string;
  "data-testid"?: string;
}

/** 居中确认/表单浮层：Escape 关闭；页脚 actions 可选。 */
export function Dialog({
  open,
  onClose,
  title,
  titleId,
  description,
  children,
  actions,
  className,
  boxClassName,
  "data-testid": testId,
}: DialogProps) {
  useEscapeKey(open, onClose);
  if (!open) return null;
  return (
    <div
      className={cn(
        "fixed inset-0 z-40 grid place-items-center bg-[rgba(40,36,24,0.24)] backdrop-blur-[1.5px]",
        className
      )}
      role="dialog"
      aria-modal="true"
      aria-labelledby={titleId}
    >
      <div
        className={cn(
          "w-[520px] max-w-[92vw] p-3.5 border border-line rounded-[13px] bg-bg shadow-[0_14px_40px_rgba(40,36,24,0.22)]",
          boxClassName
        )}
        data-testid={testId}
      >
        <p className="m-0 text-xs font-semibold text-ink" id={titleId}>
          {title}
        </p>
        {description ? (
          <p className="m-0 mt-1 text-[10.5px] leading-relaxed text-muted">
            {description}
          </p>
        ) : null}
        {children}
        {actions ? (
          <div className="mt-3 flex justify-end gap-1.5">{actions}</div>
        ) : null}
      </div>
    </div>
  );
}
