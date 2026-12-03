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
      className={cn("mconfirm", className)}
      role="dialog"
      aria-modal="true"
      aria-labelledby={titleId}
    >
      <div
        className={cn("mconfirm-box", boxClassName)}
        data-testid={testId}
      >
        <p className="mconfirm-title" id={titleId}>
          {title}
        </p>
        {description ? <p className="mconfirm-sub">{description}</p> : null}
        {children}
        {actions ? <div className="mconfirm-actions">{actions}</div> : null}
      </div>
    </div>
  );
}
