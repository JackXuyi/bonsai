"use client";

// 设置右栏三级 Segment + 滑动 pill（plan-settings-split v1）。
import Link from "next/link";
import { useLayoutEffect, useRef } from "react";
import {
  settingsL3Tab,
  settingsL3Tabs,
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
}

export function SettingsL3Tabs({ section, tabId }: SettingsL3TabsProps) {
  const listRef = useRef<HTMLDivElement>(null);
  const pillRef = useRef<HTMLDivElement>(null);
  const sectionKey = useRef<SettingsSectionId | null>(null);

  useLayoutEffect(() => {
    const list = listRef.current;
    const pill = pillRef.current;
    if (!list || !pill || section.tabs.length < 2) return;
    const active = list.querySelector<HTMLElement>(
      '.settings-l3-tab[aria-selected="true"]'
    );
    if (!active) return;
    const tr = list.getBoundingClientRect();
    const ar = active.getBoundingClientRect();
    const jump = sectionKey.current !== section.id;
    sectionKey.current = section.id;
    if (jump) {
      pill.style.transition = "none";
      requestAnimationFrame(() => {
        pill.style.transition = "";
      });
    }
    pill.style.width = `${ar.width}px`;
    pill.style.transform = `translateX(${ar.left - tr.left - 3}px)`;
    pill.style.opacity = "1";
  }, [section.id, section.tabs.length, tabId]);

  if (section.tabs.length < 2) return null;

  return (
    <div
      ref={listRef}
      className={settingsL3Tabs}
      role="tablist"
      aria-label="三级"
    >
      <div
        ref={pillRef}
        className="pointer-events-none absolute left-[3px] top-[3px] z-0 h-[calc(100%-6px)] rounded-lg bg-card opacity-0 shadow-[0_0_0_1px_var(--line),0_1px_2px_var(--line-soft)] transition-[transform,width,opacity] duration-[280ms] ease-[cubic-bezier(0.22,0.8,0.36,1)] motion-reduce:transition-none"
        aria-hidden="true"
      />
      {section.tabs.map((t) => {
        const selected = t.id === tabId;
        return (
          <Link
            key={t.id}
            href={settingsHref(section.id, t.id)}
            role="tab"
            aria-selected={selected}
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
