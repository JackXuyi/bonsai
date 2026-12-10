"use client";

// 设置双栏壳：顶栏返回对话 + 左 L2 / 窄屏 chips + 右标题/L3/内容（plan-settings-split v1）。
import Link from "next/link";
import type { ReactNode } from "react";
import {
  chromeBack,
  secondaryChrome,
  secondaryChromeCenter,
  secondaryChromeSpacer,
  secondaryTitle,
  settingsChips,
  settingsChip,
  settingsMain,
  settingsMainBlurb,
  settingsMainBody,
  settingsMainHead,
  settingsMainKicker,
  settingsMainTitle,
  settingsWorkspace,
} from "@/components/layout/chromeClasses";
import { SettingsL3Tabs } from "@/components/settings/SettingsL3Tabs";
import { SettingsNavRail } from "@/components/settings/SettingsNavRail";
import { cn } from "@/lib/cn";
import {
  SETTINGS_SECTIONS,
  settingsHref,
  type SettingsSectionDef,
  type SettingsSectionId,
} from "@/lib/settingsSections";

export interface SettingsWorkspaceProps {
  section: SettingsSectionDef;
  tabId: string;
  /** L2 切换时入场；L3 切换不入场 */
  animatePane?: boolean;
  children: ReactNode;
}

export function SettingsWorkspace({
  section,
  tabId,
  animatePane = false,
  children,
}: SettingsWorkspaceProps) {
  return (
    <div className="flex min-h-0 w-full flex-1 flex-col overflow-hidden">
      <header className={secondaryChrome(false)}>
        <Link href="/" className={chromeBack} aria-label="返回对话">
          <svg viewBox="0 0 24 24" aria-hidden="true">
            <polyline points="15 6 9 12 15 18" />
          </svg>
          <span>返回对话</span>
        </Link>
        <div className={secondaryChromeCenter}>
          <h1 className={secondaryTitle}>设置</h1>
        </div>
        <span className={secondaryChromeSpacer} aria-hidden="true" />
      </header>

      <div className={settingsWorkspace}>
        <SettingsNavRail sectionId={section.id} />

        <div className="flex h-full min-h-0 min-w-0 w-full flex-1 flex-col overflow-hidden">
          <div
            className={cn(settingsChips)}
            role="navigation"
            aria-label="设置分区"
          >
            {SETTINGS_SECTIONS.map((s) => (
              <Link
                key={s.id}
                href={settingsHref(s.id)}
                className={cn(settingsChip, "no-underline")}
                aria-pressed={s.id === section.id}
                data-testid={`settings-chip-${s.id}`}
              >
                {s.label}
              </Link>
            ))}
          </div>

          <div className={settingsMain}>
            <div className={settingsMainHead}>
              <p className={settingsMainKicker}>{section.group}</p>
              <h2 className={settingsMainTitle}>{section.label}</h2>
              <p className={settingsMainBlurb}>{section.blurb}</p>
              <SettingsL3Tabs section={section} tabId={tabId} />
            </div>
            <div
              key={`${section.id}:${animatePane ? "sec" : "tab"}:${tabId}`}
              className={cn(
                settingsMainBody,
                animatePane &&
                  "animate-settings-pane-in motion-reduce:animate-none"
              )}
              data-testid={`settings-pane-${section.id}-${tabId}`}
            >
              {children}
            </div>
          </div>
        </div>
      </div>
    </div>
  );
}

export type { SettingsSectionId };
