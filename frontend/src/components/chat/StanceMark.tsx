"use client";

// W1-T3：助手气泡立场轻量标记（非 Trace 专用）。文案稳定，便于测试断言。
import { useId, useState } from "react";
import type { DialogueFilter } from "@/lib/types";
import { cn } from "@/lib/cn";
import {
  stanceMark,
  stanceMarkBtn,
  stanceMarkBtnExplicit,
  stanceMarkDetail,
} from "./bubbleClasses";

export type StanceKind = "explicit" | "hedged" | "affirmation";

const COPY: Record<
  StanceKind,
  { label: string; detail: string }
> = {
  explicit: {
    label: "它不同意",
    detail: "这一轮它明确表达了不同看法。",
  },
  hedged: {
    label: "缓冲式反对",
    detail: "它想反对，但用了缓冲说法。",
  },
  affirmation: {
    label: "顺着说了",
    detail: "开场像无条件肯定——可点「换个说法」再试一轮。",
  },
};

/** 从 FilterReport 选出优先展示的一态（explicit > hedged > affirmation）。 */
export function stanceKindFromFilter(
  filter?: DialogueFilter | null
): StanceKind | null {
  if (!filter) return null;
  if (filter.explicit_disagreement) return "explicit";
  if (filter.hedged_disagreement) return "hedged";
  if (filter.unconditional_affirmation) return "affirmation";
  return null;
}

export function StanceMark({
  filter,
}: {
  filter?: DialogueFilter | null;
}) {
  const kind = stanceKindFromFilter(filter);
  const panelId = useId();
  const [open, setOpen] = useState(false);
  if (!kind) return null;
  const { label, detail } = COPY[kind];

  return (
    <span className={stanceMark} data-testid="stance-mark">
      <button
        type="button"
        className={cn(stanceMarkBtn, kind === "explicit" && stanceMarkBtnExplicit)}
        aria-expanded={open}
        aria-controls={panelId}
        onClick={() => setOpen((v) => !v)}
      >
        {label}
      </button>
      {open ? (
        <span id={panelId} className={stanceMarkDetail} role="note">
          {detail}
        </span>
      ) : null}
    </span>
  );
}
