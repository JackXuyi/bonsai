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
      <div className="grid place-items-center rounded-[32px] bg-[radial-gradient(circle_at_50%_42%,color-mix(in_srgb,var(--accent-wash)_90%,transparent)_0%,transparent_68%)] p-s3">
        <Model3DStage size="lg" className="empty-model3d" />
      </div>
      <div className="mt-s3 inline-flex items-center gap-s2">
        <h1 className="text-[20px] font-[650] tracking-[-0.025em] text-ink">
          {name}
        </h1>
        <span className="inline-flex items-center gap-1.5 rounded-pill border border-solid border-line bg-[color-mix(in_srgb,var(--card)_92%,transparent)] px-2.5 py-1 text-[11px] text-muted shadow-[0_1px_2px_var(--line-soft)]">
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
