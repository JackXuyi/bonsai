"use client";

// 设置索引：分组行 → 分区详情（plan-chat-first-ui v2 + settings UI polish）。
import Link from "next/link";
import { SecondaryChrome } from "@/components/layout/SecondaryChrome";
import { useSettingsIndexStatus } from "@/hooks/useSettingsIndexStatus";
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
      <div className="tab-body settings-index">
        <div className="settings-index-grid">
          {groups.map((g) => (
            <section key={g.group} className="settings-group">
              <h2 className="settings-group-label">{g.group}</h2>
              <ul className="settings-index-list">
                {g.items.map((item) => {
                  const summary = status[item.id];
                  return (
                    <li key={item.id}>
                      <Link
                        href={settingsHref(item.id)}
                        className="settings-index-row"
                        data-testid={`settings-index-${item.id}`}
                      >
                        <span className="settings-index-copy">
                          <span className="settings-index-label">
                            {item.label}
                          </span>
                          <span className="settings-index-blurb">
                            {item.blurb}
                          </span>
                        </span>
                        <span className="settings-index-meta">
                          {summary ? (
                            <span className="settings-index-status">
                              {summary}
                            </span>
                          ) : null}
                          <span
                            className="settings-index-chevron"
                            aria-hidden="true"
                          >
                            ›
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
