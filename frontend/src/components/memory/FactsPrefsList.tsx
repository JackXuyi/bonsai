"use client";

// 事实 / 偏好 / 边界（spec-m3 §2 + plan-memory-layers M3）：三段可折叠，只读。
// 空组默认收起，避免 0 条占满版面。
import { useState } from "react";
import { formatWhen } from "@/lib/format";
import type { Boundary } from "@/lib/types";
import type { MemoryFactRow, MemoryPrefRow } from "@/lib/types";
import { cn } from "@/lib/cn";
import { cardSub, cardTitle } from "@/lib/uiText";

interface FactsPrefsListProps {
  facts: MemoryFactRow[];
  preferences: MemoryPrefRow[];
  boundaries: Boundary[];
}

const CATEGORY_LABEL: Record<string, string> = {
  like: "喜欢",
  habit: "习惯",
  context: "情境",
  // 存量历史分类；新写入已禁止 preference.category=boundary
  boundary: "边界（历史）",
};

function Group({
  id,
  title,
  sub,
  count,
  children,
  empty,
}: {
  id: string;
  title: string;
  sub: string;
  count: number;
  children: React.ReactNode;
  empty: string;
}) {
  // details 无 defaultOpen；受控才能「空收起 / 有内容展开」且仍可手折。
  const [open, setOpen] = useState(count > 0);
  return (
    <details
      className="mem-group"
      id={id}
      open={open}
      onToggle={(e) => setOpen(e.currentTarget.open)}
    >
      <summary>
        <span className={cn(cardTitle, "flex-1 !text-[13px]")}>{title}</span>
        <span className={cn(cardSub, "!text-[11px]")}>
          {count} 条 · {sub}
        </span>
      </summary>
      {count === 0 ? <p className="mem-empty">{empty}</p> : children}
    </details>
  );
}

export function FactsPrefsList({ facts, preferences, boundaries }: FactsPrefsListProps) {
  return (
    <div className="card mem-groups">
      <Group
        id="mem-facts"
        title="事实"
        sub="夜间整理抽取"
        count={facts.length}
        empty="还没有抽取出事实。攒够几轮对话后自动整理。"
      >
        {facts.map((f) => (
          <div key={f.id} className="mem-row">
            <div className="mem-row-main">
              <span className="mem-text">{f.content}</span>
              <span className="mem-ts">
                置信 {f.confidence.toFixed(2)} · {formatWhen(f.ts)}
              </span>
            </div>
            <div className="mem-row-meta">
              <span className="mem-kind">fact</span>
            </div>
          </div>
        ))}
      </Group>

      <Group
        id="mem-preferences"
        title="偏好"
        sub="喜好/习惯/背景 · 置信够才升格 · 不是身份画像"
        count={preferences.length}
        empty="还没有偏好。重复提到的喜好会慢慢升上来。"
      >
        {preferences.map((p) => (
          <div key={p.id} className="mem-row">
            <div className="mem-row-main">
              <span className="mem-text">
                {CATEGORY_LABEL[p.category] ?? p.category} · {p.content}
              </span>
              <span className="mem-ts">
                置信 {p.confidence.toFixed(2)} · {formatWhen(p.ts)}
              </span>
            </div>
            <div className="mem-row-meta">
              <span className="mem-kind">{p.category}</span>
            </div>
          </div>
        ))}
      </Group>

      <Group
        id="mem-boundaries"
        title="边界"
        sub="不准做的事 · 每轮常驻 · 改删去工具页"
        count={boundaries.length}
        empty="还没设过边界。onboarding 或工具页可以补。"
      >
        {boundaries.map((b) => (
          <div key={b.id} className="mem-row boundary">
            <div className="mem-row-main">
              <span className="mem-text">{b.content}</span>
            </div>
            <div className="mem-row-meta">
              <span className="mem-kind">boundary</span>
            </div>
          </div>
        ))}
      </Group>
    </div>
  );
}
