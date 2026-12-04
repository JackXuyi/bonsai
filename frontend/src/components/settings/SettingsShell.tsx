"use client";

// 设置详情壳层：section 标题 + 单层面板（plan settings UI polish）。
// 面板内既有 `.card` 压平规则仍在 sidebar.css（复杂子选择器，D4 白名单）。
import type { HTMLAttributes, ReactNode } from "react";
import { cn } from "@/lib/cn";

export interface SettingsSectionProps {
  title?: string;
  description?: string;
  children: ReactNode;
  className?: string;
}

export function SettingsSection({
  title,
  description,
  children,
  className,
}: SettingsSectionProps) {
  return (
    <section className={cn("flex flex-col flex-shrink-0 gap-2", className)}>
      {title ? (
        <h2 className="m-0 mx-0.5 text-sm font-[650] text-muted">{title}</h2>
      ) : null}
      {description ? (
        <p className="m-0 mx-0.5 -mt-0.5 text-xs leading-snug text-faint">
          {description}
        </p>
      ) : null}
      {children}
    </section>
  );
}

export interface SettingsPanelProps extends HTMLAttributes<HTMLDivElement> {
  children: ReactNode;
  /** 预览等非列表舞台 */
  stage?: boolean;
}

export function SettingsPanel({
  children,
  className,
  stage = false,
  ...rest
}: SettingsPanelProps) {
  return (
    <div
      className={cn(
        // 保留 settings-panel 供 sidebar.css 子节点压平规则匹配
        "settings-panel flex-shrink-0",
        stage
          ? "settings-panel-stage flex flex-col items-center gap-1.5 py-2 px-0 pb-3 text-center bg-transparent shadow-none border-0"
          : "border border-line rounded-lg bg-card shadow-1 overflow-hidden",
        className
      )}
      {...rest}
    >
      {children}
    </div>
  );
}
