"use client";

// W3-T7：Jobs 只读一行——上次成功时间（不做第二调度器）。
import { useCallback, useEffect, useState } from "react";
import { CardHead } from "@/components/ui/CardHead";
import { jobList } from "@/lib/commands";
import { inTauri } from "@/lib/tauriInvoke";
import type { JobRow } from "@/lib/types";
import { uiCard, hintLine } from "@/lib/uiText";

const WATCH = [
  "consolidate",
  "calendar_remind",
  "daily_digest",
  "mail_unread_digest",
] as const;

const LABELS: Record<string, string> = {
  consolidate: "夜间整理",
  calendar_remind: "日历提醒",
  daily_digest: "日摘要",
  mail_unread_digest: "未读汇总",
};

function fmtRun(iso?: string | null) {
  if (!iso) return "尚无";
  const d = Date.parse(iso);
  if (!Number.isFinite(d)) return iso.slice(0, 16);
  const dt = new Date(d);
  const pad = (n: number) => String(n).padStart(2, "0");
  return `${pad(dt.getMonth() + 1)}-${pad(dt.getDate())} ${pad(dt.getHours())}:${pad(dt.getMinutes())}`;
}

function summarize(rows: JobRow[]): string {
  const byName = new Map(rows.map((r) => [r.name, r]));
  const parts = WATCH.map((name) => {
    const row = byName.get(name);
    const label = LABELS[name] ?? name;
    if (!row) return `${label} · —`;
    const when =
      row.lastStatus === "ok" || row.lastStatus === "success"
        ? fmtRun(row.lastRunAt)
        : row.lastRunAt
          ? `${fmtRun(row.lastRunAt)}（${row.lastStatus ?? "?"}）`
          : "尚无";
    return `${label} ${when}`;
  });
  return parts.join(" · ");
}

export function JobsBusyCard() {
  const [line, setLine] = useState("读取中…");

  const refresh = useCallback(async () => {
    if (!inTauri) {
      setLine("浏览器预览：后端未连接");
      return;
    }
    try {
      const rows = await jobList();
      setLine(summarize(rows));
    } catch {
      setLine("作业状态读不到");
    }
  }, []);

  useEffect(() => {
    void refresh();
    const t = setInterval(() => void refresh(), 30000);
    return () => clearInterval(t);
  }, [refresh]);

  return (
    <section className={uiCard} data-testid="jobs-busy-card">
      <CardHead title="它在忙什么" sub="后台作业上次成功 · 只读" />
      <p className={hintLine} data-testid="jobs-busy-line">
        {line}
      </p>
    </section>
  );
}

/** 单测用：从 job 行拼一行摘要。 */
export function jobsBusySummary(rows: JobRow[]): string {
  return summarize(rows);
}
