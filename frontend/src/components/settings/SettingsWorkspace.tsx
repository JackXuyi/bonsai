"use client";

// 设置双栏壳：顶栏返回对话 + 左 L2 / 窄屏 chips + 页头标题 + 轻文字 L3。
import Link from "next/link";
import { useEffect, useRef, useState, type ReactNode } from "react";
import {
  chromeBack,
  secondaryChrome,
  secondaryChromeCenter,
  secondaryChromeSpacer,
  secondaryTitle,
  settingsChips,
  settingsChip,
  settingsMain,
  settingsMainBody,
  settingsMainHead,
  settingsMainTitle,
  settingsSkillHeadRow,
  settingsSkillSearch,
  settingsWorkspace,
} from "@/components/layout/chromeClasses";
import { SettingsL3Tabs } from "@/components/settings/SettingsL3Tabs";
import { SettingsNavRail } from "@/components/settings/SettingsNavRail";
import { SkillPaneSearchProvider } from "@/components/settings/skillPaneSearch";
import { Input } from "@/components/ui/Input";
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
  const [paneQuery, setPaneQuery] = useState("");
  const capabilityHeader = section.id === "skill" || section.id === "mcp";
  const chipsRef = useRef<HTMLDivElement>(null);

  useEffect(() => {
    setPaneQuery("");
  }, [section.id]);

  useEffect(() => {
    const chip = chipsRef.current?.querySelector<HTMLElement>(
      `[data-testid="settings-chip-${section.id}"]`
    );
    if (!chip || typeof chip.scrollIntoView !== "function") return;
    const reduce = window.matchMedia("(prefers-reduced-motion: reduce)").matches;
    chip.scrollIntoView({
      inline: "nearest",
      block: "nearest",
      behavior: reduce ? "auto" : "smooth",
    });
  }, [section.id]);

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
            ref={chipsRef}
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
              {/* 分组名已在左栏；Skill / MCP 页头用 tab + 搜索，其它分区仍是标题 + L3 */}
              {capabilityHeader ? (
                <div className={settingsSkillHeadRow}>
                  <SettingsL3Tabs section={section} tabId={tabId} variant="header" />
                  <Input
                    size="md"
                    type="search"
                    className={settingsSkillSearch}
                    placeholder={section.id === "mcp" ? "搜索 MCP…" : "搜索 Skill…"}
                    aria-label={section.id === "mcp" ? "搜索 MCP" : "搜索 Skill"}
                    value={paneQuery}
                    onChange={(e) => setPaneQuery(e.target.value)}
                    data-testid={
                      section.id === "mcp" ? "mcp-pane-search" : "skill-pane-search"
                    }
                  />
                </div>
              ) : (
                <h2 className={settingsMainTitle}>{section.label}</h2>
              )}
              {capabilityHeader ? null : <SettingsL3Tabs section={section} tabId={tabId} />}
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
              {capabilityHeader ? (
                <SkillPaneSearchProvider
                  value={{ query: paneQuery, setQuery: setPaneQuery }}
                >
                  {children}
                </SkillPaneSearchProvider>
              ) : (
                children
              )}
            </div>
          </div>
        </div>
      </div>
    </div>
  );
}

export type { SettingsSectionId };
