"use client";

// 关系线卡（spec-l2）：旁白叙事 + 重新认识；无进度条；成功触发舞台微演。
import { useRef, useState } from "react";
import { Button } from "@/components/ui/Button";
import { CardHead } from "@/components/ui/CardHead";
import { relationshipReset } from "@/lib/commands";
import { drainRelationshipAnnouncements } from "@/lib/announcements";
import { toast, useUiStore } from "@/lib/stores/uiStore";
import { toolsRelReset, toolsStatusLine } from "./toolsClasses";
import { uiCard } from "@/lib/uiText";

const RELATIONSHIP_LABELS = ["拘谨", "熟络", "会顶嘴"];

export function RelationshipCard() {
  const rel = useUiStore((s) => s.relationship);
  const [armed, setArmed] = useState(false);
  const armTimer = useRef<ReturnType<typeof setTimeout>>();

  function line(): string {
    if (!rel) return "它靠猜对你的作息慢慢熟起来";
    if (rel.cold) return "最近有点生分，它说话收着点了。";
    if (rel.paused) return rel.pause_reason || "它先不往前凑了。";
    if (rel.stage === 0) {
      const left = 9 - (rel.day_index ?? 0);
      return left > 0
        ? `还在互相观察。大概还要 ${left} 天，看你让不让它猜。`
        : "还在互相观察——它想猜，但还没猜准过几次。";
    }
    if (rel.stage === 1) {
      return "它开始按你的作息说话了，偶尔会提你之前说过的事。";
    }
    return "现在它会直接说不同意，不绕弯子。";
  }

  function sub(): string {
    if (!rel) return "还在互相观察";
    const day =
      (rel.day_index ?? -1) >= 0 ? ` · 第 ${(rel.day_index ?? 0) + 1} 天` : "";
    return `${rel.stage_name || RELATIONSHIP_LABELS[rel.stage] || ""}${day}`;
  }

  async function reset() {
    // Two-step arm：webview 不保证原生 confirm。
    if (!armed) {
      setArmed(true);
      clearTimeout(armTimer.current);
      armTimer.current = setTimeout(() => setArmed(false), 3000);
      return;
    }
    setArmed(false);
    await relationshipReset().catch(() => {});
    await drainRelationshipAnnouncements().catch(() => {});
    useUiStore.getState().pulseModel3DReset();
    toast("重新认识了。记忆和盆栽都没动。");
  }

  return (
    <section className={uiCard} data-testid="relationship-card">
      <CardHead
        title="它对你的理解"
        sub={sub()}
        action={
          <Button
            variant={armed ? "danger" : "ghost"}
            size="sm"
            className={toolsRelReset}
            title="只清关系线，不动记忆和盆栽"
            onClick={reset}
          >
            {armed ? "再点一次" : "重新认识"}
          </Button>
        }
      />
      <p className={toolsStatusLine}>{line()}</p>
    </section>
  );
}
