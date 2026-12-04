"use client";

// 3D 活舞台（spec-l0/l1）：WebGL 成功则 canvas，否则 PokeFace 回落。
import { useCallback, useRef, useState } from "react";
import { PokeFace } from "@/components/face/PokeFace";
import { POKE_LINES } from "@/components/face/frames";
import { facePoke } from "@/lib/commands";
import { inTauri } from "@/lib/tauriInvoke";
import { useUiStore } from "@/lib/stores/uiStore";
import { useFaceFrame } from "@/hooks/useFaceFrame";
import { cueForFaceState } from "./mapping";
import {
  useModel3DCanvas,
  type Model3DInteractMode,
} from "./useModel3DCanvas";

export interface Model3DStageProps {
  /** lg=设置大舞台 / md=ChatPet（L5） */
  size?: "lg" | "md";
  className?: string;
  /** 测试或显式回落 */
  forceFallback?: boolean;
  /** 覆盖交互模式；默认 lg→stage、md→pet */
  mode?: Model3DInteractMode;
}

export function Model3DStage({
  size = "lg",
  className,
  forceFallback = false,
  mode: modeProp,
}: Model3DStageProps) {
  const canvasRef = useRef<HTMLCanvasElement>(null);
  const [fallback, setFallback] = useState(forceFallback);
  const faceState = useUiStore((s) => s.faceState);
  const growth = useUiStore((s) => s.growth);
  const stagePreview = useUiStore((s) => s.stagePreview);
  const frame = useFaceFrame();

  const dormant = stagePreview?.dormant ?? growth?.dormant ?? false;
  const cue = cueForFaceState(faceState);
  const mode: Model3DInteractMode =
    modeProp ?? (size === "md" ? "pet" : "stage");

  const onFail = useCallback(() => setFallback(true), []);

  const onPoke = useCallback(() => {
    if (inTauri) {
      facePoke().catch(() => {});
      useUiStore.getState().pushToast(
        POKE_LINES[Math.min(growth?.stage ?? 0, POKE_LINES.length - 1)],
      );
    } else {
      useUiStore.setState({ faceState: "greeted" });
      setTimeout(() => useUiStore.setState({ faceState: "calm" }), 2500);
    }
  }, [growth?.stage]);

  const use3d = !fallback && !forceFallback;

  useModel3DCanvas(canvasRef, {
    cue,
    dormant,
    onPoke,
    onFail,
    enabled: use3d,
    mode,
  });

  if (!use3d) {
    return (
      <div
        className={`model3d-stage model3d-stage-${size} model3d-fallback${className ? ` ${className}` : ""}`}
        data-testid="model3d-stage"
        data-mode="fallback"
      >
        <PokeFace size={size === "md" ? "md" : "lg"} frame={frame} />
      </div>
    );
  }

  return (
    <div
      className={`model3d-stage model3d-stage-${size}${className ? ` ${className}` : ""}`}
      data-testid="model3d-stage"
      data-mode="webgl"
      data-interact={mode}
      data-face={faceState}
    >
      <canvas
        ref={canvasRef}
        className="model3d-canvas"
        role="img"
        aria-label={
          mode === "stage"
            ? "3D 形象，拖转查看，点头点身打招呼，双击回正"
            : "3D 形象，点击打招呼"
        }
      />
    </div>
  );
}
