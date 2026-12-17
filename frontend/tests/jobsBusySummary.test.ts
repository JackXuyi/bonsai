import { describe, expect, it } from "vitest";
import { jobsBusySummary } from "@/components/settings/JobsBusyCard";
import type { JobRow } from "@/lib/types";

function row(partial: Partial<JobRow> & { name: string }): JobRow {
  return {
    id: partial.id ?? `job-${partial.name}`,
    name: partial.name,
    scheduleKind: partial.scheduleKind ?? "cron_like",
    scheduleExpr: partial.scheduleExpr ?? "daily@03:00",
    enabled: partial.enabled ?? true,
    lastRunAt: partial.lastRunAt ?? null,
    lastStatus: partial.lastStatus ?? null,
    consecutiveFails: partial.consecutiveFails ?? 0,
    payloadJson: partial.payloadJson ?? "{}",
  };
}

describe("jobsBusySummary", () => {
  it("拼出整理/提醒/摘要上次时间", () => {
    const line = jobsBusySummary([
      row({
        name: "consolidate",
        lastRunAt: "2026-11-30T03:01:00Z",
        lastStatus: "ok",
      }),
      row({ name: "calendar_remind", lastStatus: "skipped" }),
      row({
        name: "daily_digest",
        lastRunAt: "2026-11-29T21:00:00Z",
        lastStatus: "failed",
      }),
      row({ name: "mail_unread_digest", enabled: false }),
    ]);
    expect(line).toContain("夜间整理");
    expect(line).toContain("日历提醒");
    expect(line).toContain("日摘要");
    expect(line).toContain("未读汇总");
    expect(line).toContain("尚无");
  });
});
