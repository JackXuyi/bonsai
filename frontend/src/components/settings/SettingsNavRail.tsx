"use client";

// 设置左栏 L2（plan-settings-split v1）：分组 + 滑动选中 marker。
import Link from "next/link";
import { useLayoutEffect, useRef } from "react";
import {
  settingsNav,
  settingsNavGroupLabel,
  settingsNavItem,
} from "@/components/layout/chromeClasses";
import { cn } from "@/lib/cn";
import {
  settingsGroups,
  settingsHref,
  type SettingsSectionId,
} from "@/lib/settingsSections";

export interface SettingsNavRailProps {
  sectionId: SettingsSectionId;
}

export function SettingsNavRail({ sectionId }: SettingsNavRailProps) {
  const groups = settingsGroups();
  const railRef = useRef<HTMLDivElement>(null);
  const markerRef = useRef<HTMLDivElement>(null);
  const placed = useRef(false);

  useLayoutEffect(() => {
    const rail = railRef.current;
    const marker = markerRef.current;
    if (!rail || !marker) return;
    const active = rail.querySelector<HTMLElement>(
      '.settings-nav-item[aria-current="page"]'
    );
    if (!active) return;
    const r = rail.getBoundingClientRect();
    const a = active.getBoundingClientRect();
    const y = a.top - r.top + rail.scrollTop;
    if (!placed.current) {
      marker.style.transition = "none";
      placed.current = true;
      requestAnimationFrame(() => {
        marker.style.transition = "";
      });
    }
    marker.style.height = `${a.height}px`;
    marker.style.transform = `translateY(${y}px)`;
    marker.style.opacity = "1";
  }, [sectionId]);

  return (
    <nav className={settingsNav} aria-label="设置导航">
      <div className="relative" ref={railRef}>
        <div
          ref={markerRef}
          className="pointer-events-none absolute left-0 right-0 top-0 z-0 rounded-[10px] bg-accent-wash opacity-0 shadow-[inset_2px_0_0_var(--accent)] transition-[transform,height,opacity] duration-[280ms] ease-[cubic-bezier(0.22,0.8,0.36,1)] will-change-transform motion-reduce:transition-none"
          aria-hidden="true"
        />
        {groups.map((g, gi) => (
          <div
            key={g.group}
            className={cn("relative z-[1]", gi > 0 && "mt-4")}
          >
            <p className={settingsNavGroupLabel}>{g.group}</p>
            <ul className="m-0 flex list-none flex-col gap-0.5 p-0">
              {g.items.map((item) => {
                const current = item.id === sectionId;
                return (
                  <li key={item.id}>
                    <Link
                      href={settingsHref(item.id)}
                      className={cn(settingsNavItem, "no-underline")}
                      aria-current={current ? "page" : undefined}
                      data-testid={`settings-nav-${item.id}`}
                    >
                      {item.label}
                    </Link>
                  </li>
                );
              })}
            </ul>
          </div>
        ))}
      </div>
    </nav>
  );
}
