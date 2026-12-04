"use client";

// 运维 / 权限分区入口：指向独立审计时间线，避免 compact 与 full 双份列表。
import Link from "next/link";
import { settingsAuditHref } from "@/lib/settingsSections";

export function AuditNavCard() {
  return (
    <div className="card agent-card" data-testid="audit-nav-card">
      <p className="card-title">工具调用审计</p>
      <p className="hint-line">
        查看全部工具调用时间线（参数摘要、拒绝 / 错误、任务关联）。筛选与分页在审计页完成。
      </p>
      <Link
        href={settingsAuditHref()}
        className="ui-btn ui-btn-ghost ui-btn-sm agent-audit-cta"
      >
        打开工具审计
      </Link>
    </div>
  );
}
