"use client";

// 形象页预览舞台（spec-l4 · v3 P1）：与人格页同 stage-bleed；失败回落 PokeFace。
import { stageBleed, stageBleedHint } from "@/components/face/faceClasses";
import { Model3DStage } from "@/components/face/model3d/Model3DStage";

export function PresencePreviewStage() {
  return (
    <div
      className={`${stageBleed} presence-preview`}
      data-testid="presence-preview"
    >
      <Model3DStage size="lg" />
      <p className={stageBleedHint} data-testid="presence-stage-hint">
        点一下跟它打招呼。下面可以改称呼和样子。
      </p>
    </div>
  );
}
