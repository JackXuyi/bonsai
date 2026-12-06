"use client";

// 3D 活舞台（spec-l0–l5）：优先 GLB，否则占位；WebGL 失败 → PokeFace。
// PERSONA_3D_SHELVED 时默认回落 PNG（3D 方案暂搁）。
import { useCallback, useRef, useState } from "react";
import { PokeFace } from "@/components/face/PokeFace";
import {
  model3dCanvasClass,
  model3dStageClass,
} from "@/components/face/faceClasses";
import { POKE_LINES } from "@/components/face/frames";
import { facePoke } from "@/lib/commands";
import { inTauri } from "@/lib/tauriInvoke";
import { useUiStore } from "@/lib/stores/uiStore";
import { useFaceFrame } from "@/hooks/useFaceFrame";
import type { FaceState } from "@/lib/types";
import { cueForFaceState } from "./mapping";
import { PERSONA_3D_SHELVED } from "./persona3dFlags";
import type { Model3DAssetKind } from "./sceneHandle";
import {
  useModel3DCanvas,
  type Model3DInteractMode,
} from "./useModel3DCanvas";

export interface Model3DStageProps {
  /** lg=设置大舞台 / md=ChatPet（L5） */
  size?: "lg" | "md";
  className?: string;
  /** 测试或显式回落；默认跟随 PERSONA_3D_SHELVED */
  forceFallback?: boolean;
  /** 覆盖交互模式；默认 lg→stage、md→pet */
  mode?: Model3DInteractMode;
  /** 覆盖全局 faceState（ChatPet 流式 thinking） */
  stateOverride?: FaceState;
}

export function Model3DStage({
  size = "lg",
  className,
  forceFallback = PERSONA_3D_SHELVED,
  mode: modeProp,
  stateOverride,
}: Model3DStageProps) {
  const canvasRef = useRef<HTMLCanvasElement>(null);
  const [fallback, setFallback] = useState(forceFallback);
  const [asset, setAsset] = useState<Model3DAssetKind | null>(null);
  const faceState = useUiStore((s) => s.faceState);
  const growth = useUiStore((s) => s.growth);
  const stagePreview = useUiStore((s) => s.stagePreview);
  const oneShotAt = useUiStore((s) => s.model3dOneShotAt);
  const frame = useFaceFrame();

  const shown = stateOverride ?? faceState;
  const dormant = stagePreview?.dormant ?? growth?.dormant ?? false;
  const cue = cueForFaceState(shown);
  const mode: Model3DInteractMode =
    modeProp ?? (size === "md" ? "pet" : "stage");

  const onFail = useCallback(() => setFallback(true), []);
  const onAsset = useCallback((kind: Model3DAssetKind) => setAsset(kind), []);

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
    onAsset,
    enabled: use3d,
    mode,
    oneShotAt,
  });

  if (!use3d) {
    return (
      <div
        className={model3dStageClass(size, true, className)}
        data-testid="model3d-stage"
        data-mode="fallback"
        data-face={shown}
        data-dormant={dormant ? "true" : "false"}
      >
        <PokeFace
          size={size === "md" ? "md" : "lg"}
          frame={frame}
          stateOverride={stateOverride}
        />
      </div>
    );
  }

  return (
    <div
      className={model3dStageClass(size, false, className)}
      data-testid="model3d-stage"
      data-mode="webgl"
      data-interact={mode}
      data-asset={asset ?? "pending"}
      data-face={shown}
      data-dormant={dormant ? "true" : "false"}
    >
      <canvas
        ref={canvasRef}
        className={model3dCanvasClass(size)}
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
