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

/** 居中确认/表单浮层：Escape 关闭；页脚 actions 可选。形态参考 antd Modal。 */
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
        "fixed inset-0 z-40 grid place-items-center bg-[rgba(40,36,24,0.45)]",
        className
      )}
      role="dialog"
      aria-modal="true"
      aria-labelledby={titleId}
    >
      <div
        className={cn(
          "w-[520px] max-w-[92vw] border border-solid border-line rounded-[8px] bg-card shadow-3 overflow-hidden",
          boxClassName
        )}
        data-testid={testId}
      >
        <div className="px-5 pt-4 pb-3">
          <p className="m-0 text-md font-semibold text-ink" id={titleId}>
            {title}
          </p>
          {description ? (
            <p className="m-0 mt-1.5 text-sm leading-relaxed text-muted">
              {description}
            </p>
          ) : null}
        </div>
        {children ? <div className="px-5 pb-2">{children}</div> : null}
        {actions ? (
          <div className="flex justify-end gap-2 px-5 py-3 border-t border-line-soft bg-[color-mix(in_srgb,var(--card)_92%,var(--bg))]">
            {actions}
          </div>
        ) : null}
      </div>
    </div>
  );
}
