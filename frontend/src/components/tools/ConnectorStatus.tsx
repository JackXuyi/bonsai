// 连接器卡底状态行：替代裸 .status-line，用 tone 区分关/需操作/正常/错误。
import type { ReactNode } from "react";
import { cn } from "@/lib/cn";
import { hintLine } from "@/lib/uiText";

export type ConnectorStatusTone = "muted" | "ok" | "warn" | "danger";

export interface ConnectorStatusProps {
  children: ReactNode;
  tone?: ConnectorStatusTone;
  /** 左侧小圆点（感知层等） */
  dot?: boolean;
  className?: string;
  "data-testid"?: string;
}

const toneClass: Record<ConnectorStatusTone, string> = {
  muted: "text-faint",
  ok: "text-accent-ink",
  warn: "text-warn",
  danger: "text-danger",
};

const dotClass: Record<ConnectorStatusTone, string> = {
  muted: "bg-faint",
  ok: "bg-ok",
  warn: "bg-warn",
  danger: "bg-danger",
};

export function ConnectorStatus({
  children,
  tone = "muted",
  dot = false,
  className,
  "data-testid": testId,
}: ConnectorStatusProps) {
  return (
    <p
      className={cn(
        "m-0 flex items-center gap-1.5 border-0 border-t border-dashed border-line-soft pt-1.5",
        hintLine,
        toneClass[tone],
        className
      )}
      role="status"
      data-testid={testId}
    >
      {dot ? (
        <span
          className={cn("h-1.5 w-1.5 flex-none rounded-full", dotClass[tone])}
          aria-hidden
        />
      ) : null}
      <span className="min-w-0">{children}</span>
    </p>
  );
}

/** 关总开关时的引导句；与 opacity 降权一起用。 */
export function ConnectorOffHint({ children }: { children: ReactNode }) {
  return <p className={cn(hintLine, "m-0")}>{children}</p>;
}

/** 本会话 / 子分组小标题。 */
export function ConnectorGroupLabel({ children }: { children: ReactNode }) {
  return (
    <p className="m-0 text-[11px] font-medium tracking-wide text-muted">
      {children}
    </p>
  );
}
