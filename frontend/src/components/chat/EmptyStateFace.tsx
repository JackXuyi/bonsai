"use client";

// 对话空态大脸（v3 P2）：与设置页同 Model3DStage 视觉语言；失败回落 PokeFace。
import { useEffect } from "react";
import { Model3DStage } from "@/components/face/model3d/Model3DStage";
import { MOOD_COLORS, MOODS } from "@/components/face/frames";
import { usePersonaStore } from "@/lib/stores/personaStore";
import { useUiStore } from "@/lib/stores/uiStore";
import { emptyFace } from "@/components/face/faceClasses";
import { moodDot } from "@/components/layout/chromeClasses";

export function EmptyStateFace() {
  const name = usePersonaStore((s) => s.name);
  const faceState = useUiStore((s) => s.faceState);
  const ensurePersona = usePersonaStore((s) => s.ensureLoaded);

  useEffect(() => {
    ensurePersona();
  }, [ensurePersona]);

  const mood = MOODS[faceState] ?? MOODS.calm;
  const dotColor = MOOD_COLORS[faceState] ?? MOOD_COLORS.calm;

  return (
    <div className={emptyFace} data-testid="empty-state-face">
      <Model3DStage size="lg" className="empty-model3d" />
      <div className="mt-s3 inline-flex items-center gap-s2">
        <h1 className="text-balance text-xl font-semibold text-ink">{name}</h1>
        <span className="inline-flex items-center gap-s1 rounded-pill border border-solid border-line-soft bg-bg-sunk px-s2 py-s1 text-xs text-muted">
          {/* 动态情绪点色值随 faceState 切换 */}
          <i
            className={moodDot}
            style={{ background: dotColor }}
            aria-hidden="true"
          />
          <span>{mood}</span>
        </span>
      </div>
    </div>
  );
}
