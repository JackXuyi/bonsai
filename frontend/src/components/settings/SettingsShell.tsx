"use client";

// 设置详情壳层：section 标题 + 单层面板（plan settings UI polish）。
// 面板内既有 `.card` 由 CSS 压平，避免卡片墙。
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
    <section className={cn("settings-block", className)}>
      {title ? <h2 className="settings-block-title">{title}</h2> : null}
      {description ? <p className="settings-block-desc">{description}</p> : null}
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
        "settings-panel",
        stage && "settings-panel-stage",
        className
      )}
      {...rest}
    >
      {children}
    </div>
  );
}
