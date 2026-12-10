"use client";

// 最近事件（spec-m3 §2）：kind 可筛 · 派生默认隐藏；随设置右栏单层滚动。
import { useMemo, useState } from "react";
import { CardHead } from "@/components/ui/CardHead";
import { cn } from "@/lib/cn";
import { formatWhen } from "@/lib/format";
import type { KindCount, MemoryEventRow } from "@/lib/types";
import { uiCard } from "@/lib/uiText";
import {
  memEmpty,
  memEventScroll,
  memKind,
  memKindChip,
  memKindChipOff,
  memKindChipOn,
  memKinds,
  memRow,
  memRowDerived,
  memRowMain,
  memRowMeta,
  memText,
  memToggle,
  memTs,
} from "./classes";

interface EventListProps {
  rows: MemoryEventRow[];
  /** 按 kind 分组的计数（可点筛选） */
  byKind: KindCount[];
}

export function EventList({ rows, byKind }: EventListProps) {
  const [kind, setKind] = useState<string | null>(null);
  const [showDerived, setShowDerived] = useState(false);

  const derivedCount = useMemo(
    () => rows.reduce((n, r) => n + (r.derived ? 1 : 0), 0),
    [rows]
  );

  const filtered = useMemo(
    () =>
      rows.filter((r) => {
        if (!showDerived && r.derived) return false;
        if (kind !== null && r.kind !== kind) return false;
        return true;
      }),
    [rows, kind, showDerived]
  );

  function toggleKind(next: string) {
    setKind((cur) => (cur === next ? null : next));
  }

  return (
    <div className={uiCard} id="mem-events">
      <CardHead
        title="最近事件"
        sub="时间倒序 · 派生默认隐藏"
        action={
          derivedCount > 0 ? (
            <button
              type="button"
              className={memToggle}
              aria-pressed={showDerived}
              onClick={() => setShowDerived((v) => !v)}
            >
              {showDerived ? "隐藏派生" : `显示派生 ${derivedCount}`}
            </button>
          ) : undefined
        }
      />

      {byKind.length > 0 && (
        <div className={memKinds} role="group" aria-label="按类型筛选">
          {byKind.map((k) => (
            <button
              key={k.kind}
              type="button"
              className={cn(memKindChip, kind === k.kind ? memKindChipOn : memKindChipOff)}
              aria-pressed={kind === k.kind}
              onClick={() => toggleKind(k.kind)}
            >
              {k.kind} {k.count}
            </button>
          ))}
        </div>
      )}

      {rows.length === 0 ? (
        <p className={memEmpty}>还没有事件。跟它说句话，这里就长东西了。</p>
      ) : filtered.length === 0 ? (
        <p className={memEmpty}>
          {kind
            ? `当前筛选没有「${kind}」事件。点 chip 取消筛选，或打开派生。`
            : "当前可见事件为空。试试显示派生。"}
        </p>
      ) : (
        <div className={memEventScroll}>
          {filtered.map((r) => (
            <div
              key={r.id}
              className={cn(memRow, r.derived && memRowDerived)}
              data-derived={r.derived ? "1" : "0"}
            >
              <div className={memRowMain}>
                <span className={cn(memText, r.derived ? "text-muted" : "text-ink")}>
                  {r.content}
                </span>
                <span className={cn(memTs, "text-muted")}>{formatWhen(r.ts)}</span>
              </div>
              <div className={memRowMeta}>
                <span className={memKind}>{r.kind}</span>
              </div>
            </div>
          ))}
        </div>
      )}
    </div>
  );
}
