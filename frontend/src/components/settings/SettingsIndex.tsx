"use client";

// 设置索引：分组行 → 分区详情（plan-chat-first-ui v2 + settings UI polish）。
import Link from "next/link";
import { SecondaryChrome } from "@/components/layout/SecondaryChrome";
import {
  settingsGroupLabel,
  settingsIndex,
  settingsIndexBlurb,
  settingsIndexChevron,
  settingsIndexCopy,
  settingsIndexGrid,
  settingsIndexLabel,
  settingsIndexList,
  settingsIndexMeta,
  settingsIndexRow,
  settingsIndexStatus,
  tabBody,
} from "@/components/layout/chromeClasses";
import { useSettingsIndexStatus } from "@/hooks/useSettingsIndexStatus";
import { cn } from "@/lib/cn";
import { settingsGroups, settingsHref } from "@/lib/settingsSections";

export function SettingsIndex() {
  const groups = settingsGroups();
  const status = useSettingsIndexStatus();

  return (
    <>
      <SecondaryChrome
        title="设置"
        description="先调陪伴感，再调模型与权限。改完可立刻回到对话。"
      />
      <div className={cn(tabBody, settingsIndex)}>
        <div className={settingsIndexGrid}>
          {groups.map((g) => (
            <section key={g.group} className="settings-group">
              <h2 className={settingsGroupLabel}>{g.group}</h2>
              <ul className={settingsIndexList}>
                {g.items.map((item) => {
                  const summary = status[item.id];
                  return (
                    <li key={item.id}>
                      <Link
                        href={settingsHref(item.id)}
                        className={cn(settingsIndexRow, "group")}
                        data-testid={`settings-index-${item.id}`}
                      >
                        <span className={settingsIndexCopy}>
                          <span className={settingsIndexLabel}>
                            {item.label}
                          </span>
                          <span className={settingsIndexBlurb}>
                            {item.blurb}
                          </span>
                        </span>
                        <span className={settingsIndexMeta}>
                          {summary ? (
                            <span className={settingsIndexStatus}>
                              {summary}
                            </span>
                          ) : null}
                          <span
                            className={settingsIndexChevron}
                            aria-hidden="true"
                          >
                            <svg viewBox="0 0 24 24">
                              <polyline points="9 6 15 12 9 18" />
                            </svg>
                          </span>
                        </span>
                      </Link>
                    </li>
                  );
                })}
              </ul>
            </section>
          ))}
        </div>
      </div>
    </>
  );
}
