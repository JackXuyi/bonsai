"use client";

// 设置详情壳层：section 标题 + 单层面板（plan settings UI polish）。
import type { HTMLAttributes, ReactNode } from "react";
import { Card } from "@/components/ui/Card";
import { cn } from "@/lib/cn";

/** 面板内直接子卡压平（避免边框套边框）；分隔线只写上边框，preflight 关闭时不能用 border-solid 全边。 */
const panelFlatten =
  "[&>.card]:rounded-none [&>.card]:border-0 [&>.card]:bg-transparent [&>.card]:px-[14px] [&>.card]:py-3 [&>.card]:shadow-none [&>.card+*]:![border-top:1px_solid_var(--line-soft)] [&>*+.card]:![border-top:1px_solid_var(--line-soft)]";

const panelChildPad =
  "[&>:not(.card):not(.settings-embed)]:px-[14px] [&>:not(.card):not(.settings-embed)]:py-3";

export interface SettingsSectionProps {
  title?: ReactNode;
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
        <h2 className="m-0 mx-0.5 text-[12.5px] font-[650] tracking-[-0.01em] text-faint">
          {title}
        </h2>
      ) : null}
      {description ? (
        <p
          className={cn(
            "m-0 mx-0.5 text-xs leading-snug text-faint",
            title ? "-mt-0.5" : null
          )}
        >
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
  if (stage) {
    return (
      <div
        className={cn(
          "settings-panel settings-panel-stage flex-shrink-0 flex flex-col items-center gap-1.5 py-2 px-0 pb-3 text-center bg-transparent shadow-none border-0",
          panelFlatten,
          className
        )}
        {...rest}
      >
        {children}
      </div>
    );
  }
  return (
    <Card
      tone="soft"
      className={cn(
        "settings-panel flex-shrink-0 gap-0 overflow-hidden rounded-[10px] border-line-soft p-0 shadow-none",
        panelFlatten,
        panelChildPad,
        className
      )}
      {...rest}
    >
      {children}
    </Card>
  );
}
