"use client";

// 设置右栏三级：轻文字 Tab + 底边滑动指示（非分段胶囊）。
import Link from "next/link";
import { useLayoutEffect, useRef } from "react";
import {
  settingsL3Ink,
  settingsL3Tab,
  settingsL3Tabs,
  settingsSkillTabs,
} from "@/components/layout/chromeClasses";
import { cn } from "@/lib/cn";
import {
  settingsHref,
  type SettingsSectionDef,
  type SettingsSectionId,
} from "@/lib/settingsSections";

export interface SettingsL3TabsProps {
  section: SettingsSectionDef;
  tabId: string;
  /** header：Skill / MCP 页头一级 tab */
  variant?: "l3" | "header";
}

const INK_PAD = 12;

export function SettingsL3Tabs({
  section,
  tabId,
  variant = "l3",
}: SettingsL3TabsProps) {
  const listRef = useRef<HTMLDivElement>(null);
  const inkRef = useRef<HTMLDivElement>(null);
  const sectionKey = useRef<SettingsSectionId | null>(null);

  useLayoutEffect(() => {
    const list = listRef.current;
    const ink = inkRef.current;
    if (!list || !ink || section.tabs.length < 2) return;
    const active = list.querySelector<HTMLElement>(
      '.settings-l3-tab[aria-selected="true"]'
    );
    if (!active) return;
    const tr = list.getBoundingClientRect();
    const ar = active.getBoundingClientRect();
    const jump = sectionKey.current !== section.id;
    sectionKey.current = section.id;
    if (jump) {
      ink.style.transition = "none";
      requestAnimationFrame(() => {
        ink.style.transition = "";
      });
    }
    ink.style.width = `${Math.max(16, ar.width - INK_PAD * 2)}px`;
    ink.style.transform = `translateX(${ar.left - tr.left + INK_PAD}px)`;
    ink.style.opacity = "1";
  }, [section.id, section.tabs.length, tabId]);

  if (section.tabs.length < 2) return null;

  return (
    <div
      ref={listRef}
      className={variant === "header" ? settingsSkillTabs : settingsL3Tabs}
      role="tablist"
      aria-label={variant === "header" ? section.label : "三级"}
    >
      <div ref={inkRef} className={settingsL3Ink} aria-hidden="true" />
      {section.tabs.map((t) => {
        const selected = t.id === tabId;
        return (
          <Link
            key={t.id}
            href={settingsHref(section.id, t.id)}
            role="tab"
            aria-selected={selected}
            title={t.label}
            className={cn(settingsL3Tab, "no-underline")}
            data-testid={`settings-tab-${section.id}-${t.id}`}
          >
            {t.label}
          </Link>
        );
      })}
    </div>
  );
}
