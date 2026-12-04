"use client";

// 最近事件（spec-m3 §2）：kind 可筛 · 派生默认隐藏 · 列表限高滚动。
import { useMemo, useState } from "react";
import { CardHead } from "@/components/ui/CardHead";
import { formatWhen } from "@/lib/format";
import type { KindCount, MemoryEventRow } from "@/lib/types";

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
    <div className="card" id="mem-events">
      <CardHead
        title="最近事件"
        sub="时间倒序 · 派生默认隐藏"
        action={
          derivedCount > 0 ? (
            <button
              type="button"
              className="mem-toggle"
              aria-pressed={showDerived}
              onClick={() => setShowDerived((v) => !v)}
            >
              {showDerived ? "隐藏派生" : `显示派生 ${derivedCount}`}
            </button>
          ) : undefined
        }
      />

      {byKind.length > 0 && (
        <div className="mem-kinds" role="group" aria-label="按类型筛选">
          {byKind.map((k) => (
            <button
              key={k.kind}
              type="button"
              className={`mem-kind-chip${kind === k.kind ? " on" : ""}`}
              aria-pressed={kind === k.kind}
              onClick={() => toggleKind(k.kind)}
            >
              {k.kind} {k.count}
            </button>
          ))}
        </div>
      )}

      {rows.length === 0 ? (
        <p className="mem-empty">还没有事件。跟它说句话，这里就长东西了。</p>
      ) : filtered.length === 0 ? (
        <p className="mem-empty">
          {kind
            ? `当前筛选没有「${kind}」事件。点 chip 取消筛选，或打开派生。`
            : "当前可见事件为空。试试显示派生。"}
        </p>
      ) : (
        <div className="mem-event-scroll">
          {filtered.map((r) => (
            <div
              key={r.id}
              className={`mem-row${r.derived ? " derived" : ""}`}
              data-derived={r.derived ? "1" : "0"}
            >
              <div className="mem-row-main">
                <span className="mem-text">{r.content}</span>
                <span className="mem-ts">{formatWhen(r.ts)}</span>
              </div>
              <div className="mem-row-meta">
                <span className="mem-kind">{r.kind}</span>
              </div>
            </div>
          ))}
        </div>
      )}
    </div>
  );
}
