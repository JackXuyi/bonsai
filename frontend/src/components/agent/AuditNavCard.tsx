"use client";

// 运维 / 权限分区入口：指向独立审计时间线，避免 compact 与 full 双份列表。
import Link from "next/link";
import { settingsAuditHref } from "@/lib/settingsSections";
import { hintLine, cardTitle } from "@/lib/uiText";

export function AuditNavCard() {
  return (
    <div className="card" data-testid="audit-nav-card">
      <p className={cardTitle}>工具调用审计</p>
      <p className={hintLine}>
        查看全部工具调用时间线（参数摘要、拒绝 / 错误、任务关联）。筛选与分页在审计页完成。
      </p>
      <Link
        href={settingsAuditHref()}
        className="mt-2 inline-flex items-center justify-center min-h-9 px-3 rounded-sm text-xs font-semibold text-muted hover:text-ink hover:bg-line-soft"
      >
        打开工具审计
      </Link>
    </div>
  );
}
