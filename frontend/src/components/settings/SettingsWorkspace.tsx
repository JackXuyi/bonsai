"use client";

// 设置双栏壳：顶栏返回对话 + 左 L2 / 窄屏 chips + 静默页头 + 轻文字 L3。
import Link from "next/link";
import { useEffect, useState, type ReactNode } from "react";
import { OpIcon } from "@/components/ui/OpIcons";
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
  settingsMainBlurbToggle,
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
  const [blurbOpen, setBlurbOpen] = useState(false);
  const [paneQuery, setPaneQuery] = useState("");
  const capabilityHeader = section.id === "skill" || section.id === "mcp";

  // 换分区收回说明，保持静默页头默认态。
  useEffect(() => {
    setBlurbOpen(false);
  }, [section.id]);

  useEffect(() => {
    setPaneQuery("");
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
              {capabilityHeader ? null : blurbOpen ? (
                <p className={settingsMainBlurb}>{section.blurb}</p>
              ) : (
                <button
                  type="button"
                  className={settingsMainBlurbToggle}
                  aria-expanded={false}
                  aria-label="了解这个分区"
                  title="了解这个分区"
                  onClick={() => setBlurbOpen(true)}
                >
                  <OpIcon name="info" className="h-3.5 w-3.5" />
                </button>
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
