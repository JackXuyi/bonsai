"use client";

// 运维 / 权限分区入口：指向独立审计时间线，避免 compact 与 full 双份列表。
import { useRouter } from "next/navigation";
import { Button } from "@/components/ui/Button";
import { CardHead } from "@/components/ui/CardHead";
import { settingsAuditHref } from "@/lib/settingsSections";

export function AuditNavCard() {
  const router = useRouter();
  return (
    <div
      className="flex flex-col gap-2 border-0 border-t border-solid border-line-soft bg-transparent"
      data-testid="audit-nav-card"
    >
      <CardHead
        title="工具调用审计"
        sub="查看全部工具调用时间线（参数摘要、拒绝 / 错误、任务关联）。筛选与分页在审计页完成。"
      />
      <div>
        <Button
          variant="secondary"
          size="xs"
          onClick={() => router.push(settingsAuditHref())}
        >
          打开工具审计
        </Button>
      </div>
    </div>
  );
}
