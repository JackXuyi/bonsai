"use client";

// 模型卡状态：短标记用图标，完整含义走 title / aria-label。
import { OpIcon } from "@/components/ui/OpIcons";

export function ModelStatusMarks({
  active = false,
  thinkOk = true,
  ramHint,
}: {
  active?: boolean;
  thinkOk?: boolean;
  ramHint?: string;
}) {
  if (!active && thinkOk && !ramHint) return null;
  return (
    <span className="inline-flex items-center gap-1">
      {active ? (
        <span role="img" aria-label="使用中" title="使用中" className="text-accent">
          <OpIcon name="check" />
        </span>
      ) : null}
      {thinkOk ? null : (
        <span
          role="img"
          aria-label="思维链不可关"
          title="思维链不可关"
          className="text-[#8a5a1e]"
        >
          <OpIcon name="alert" />
        </span>
      )}
      {ramHint ? (
        <span role="img" aria-label={`需 ${ramHint}`} title={`需 ${ramHint}`} className="text-muted">
          <OpIcon name="chip" />
        </span>
      ) : null}
    </span>
  );
}
