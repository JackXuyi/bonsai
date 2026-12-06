"use client";

// 人格卡（spec-m4 §4A + persona-3d L1）：此刻置前；规矩默认折叠；人话外壳。
import { useCallback, useEffect, useState } from "react";
import { CardHead } from "@/components/ui/CardHead";
import { personaSnapshot } from "@/lib/commands";
import { inTauri } from "@/lib/tauriInvoke";
import { useTauriEvent } from "@/lib/tauriListen";
import type { PersonaSnapshot, RelationshipMode } from "@/lib/types";
import { cn } from "@/lib/cn";
import { uiCard, hintLine } from "@/lib/uiText";
import {
  toolsPersonaCount,
  toolsPersonaDormant,
  toolsPersonaFold,
  toolsPersonaItems,
  toolsPersonaNow,
  toolsPersonaRulesLabel,
  toolsStatusLine,
} from "./toolsClasses";

/** 语气档中文映射（spec-m4 §4A，含 rusty）。 */
export const MODE_LABEL: Record<RelationshipMode, string> = {
  reserved: "拘谨",
  familiar: "熟络",
  direct: "会顶嘴",
  rusty: "生疏",
};

const GROWTH_NAMES = ["破土", "抽枝", "成形", "成景"];

const FACE_LABEL: Record<string, string> = {
  calm: "平静",
  focused: "专注",
  sleepy: "犯困",
  greeted: "打过招呼",
  displeased: "不高兴",
  thinking: "在想",
  proud: "得意",
};

function disagreementLine(
  budget: NonNullable<PersonaSnapshot["disagreementBudget"]>,
): string {
  if (budget.overdue) return "这阵子太顺着你了。";
  return "还会顶你两句，不只是附和。";
}

export function PersonaCard() {
  const [snap, setSnap] = useState<PersonaSnapshot | null>(null);
  const [error, setError] = useState<string | null>(null);

  const refresh = useCallback(async () => {
    if (!inTauri) return;
    try {
      setSnap(await personaSnapshot());
      setError(null);
    } catch (err) {
      setError(String(err));
    }
  }, []);

  useEffect(() => {
    void refresh();
  }, [refresh]);

  useTauriEvent<unknown>("relationship:stage", () => void refresh());
  useTauriEvent<unknown>("growth:stage", () => void refresh());
  useTauriEvent<unknown>("face:state", () => void refresh());

  if (error) {
    return (
      <div className={uiCard}>
        <CardHead title="此刻" />
        <p className={toolsStatusLine}>读不到它现在的状态：{error}</p>
      </div>
    );
  }

  if (!snap) {
    return null;
  }

  const growthName = GROWTH_NAMES[snap.growthStage] ?? "破土";
  const faceName = FACE_LABEL[snap.faceState] ?? snap.faceState;
  const ruleCount =
    snap.card.constitutionItems.length + snap.card.bannedForms.length;

  return (
    <div className={uiCard} data-testid="persona-card">
      <CardHead title="此刻" sub="底子定了；换模型也还是它" />

      <div className={toolsPersonaNow} data-testid="persona-now">
        <span>
          语气：<strong>{MODE_LABEL[snap.relationshipMode]}</strong>
        </span>
        <span>
          表情：<strong>{faceName}</strong>
          {snap.dormant && (
            <em className={toolsPersonaDormant}>（休眠中）</em>
          )}
        </span>
        <span>
          形态：<strong>{growthName}</strong>
        </span>
      </div>

      {snap.disagreementBudget ? (
        <p
          className={hintLine}
          data-testid="disagreement-budget"
          title={`近 ${snap.disagreementBudget.turnsWithout}/${snap.disagreementBudget.perTurns} 轮无实质反对`}
        >
          {disagreementLine(snap.disagreementBudget)}
        </p>
      ) : null}

      <details className={toolsPersonaFold} data-testid="persona-rules">
        <summary>
          它守着的规矩
          <span className={toolsPersonaCount}>{ruleCount} 条</span>
        </summary>
        {snap.card.constitutionItems.length > 0 && (
          <>
            <p className={cn(hintLine, toolsPersonaRulesLabel)}>底线</p>
            <ul className={toolsPersonaItems}>
              {snap.card.constitutionItems.map((item, i) => (
                <li key={`c-${i}`}>{item}</li>
              ))}
            </ul>
          </>
        )}
        {snap.card.bannedForms.length > 0 && (
          <>
            <p className={cn(hintLine, toolsPersonaRulesLabel)}>不这么说</p>
            <ul className={toolsPersonaItems}>
              {snap.card.bannedForms.map((item, i) => (
                <li key={`b-${i}`}>不说「{item}」</li>
              ))}
            </ul>
          </>
        )}
      </details>
    </div>
  );
}
