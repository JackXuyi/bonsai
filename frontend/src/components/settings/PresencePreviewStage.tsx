"use client";

// 形象页预览舞台（spec-l4）：与人格页共用 Model3DStage；失败回落 PokeFace。
import { Model3DStage } from "@/components/face/model3d/Model3DStage";
import { SettingsPanel } from "@/components/settings/SettingsShell";

export function PresencePreviewStage() {
  return (
    <SettingsPanel
      stage
      className="presence-preview"
      data-testid="presence-preview"
    >
      <Model3DStage size="lg" />
      <p className="hint-line" data-testid="presence-stage-hint">
        拖一拖转个身；点一下跟它打招呼。下面可以改称呼和样子。
      </p>
    </SettingsPanel>
  );
}
