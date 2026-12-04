"use client";

// 对话空态大脸（v3 P2）：与设置页同 Model3DStage 视觉语言；失败回落 PokeFace。
import { useEffect } from "react";
import { Model3DStage } from "@/components/face/model3d/Model3DStage";
import { MOOD_COLORS, MOODS } from "@/components/face/frames";
import { usePersonaStore } from "@/lib/stores/personaStore";
import { useUiStore } from "@/lib/stores/uiStore";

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
    <div className="empty-face" data-testid="empty-state-face">
      <div className="empty-halo">
        <Model3DStage size="lg" className="empty-model3d" />
      </div>
      <div className="empty-identity">
        <h1 className="empty-title">{name}</h1>
        <span className="empty-mood">
          {/* 动态情绪点色值随 faceState 切换 */}
          <i
            className="mood-dot"
            style={{ background: dotColor }}
            aria-hidden="true"
          />
          <span>{mood}</span>
        </span>
      </div>
    </div>
  );
}
