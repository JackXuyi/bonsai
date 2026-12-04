// 活舞台场景句柄契约（占位 / GLB 共用）。
import type { PerspectiveCamera, Scene, Group, Vector2 } from "three";
import type { Model3DCue } from "./mapping";

export type HitPart = "head" | "face" | "body";

export type Model3DAssetKind = "glb" | "placeholder";

export interface Model3DSceneHandle {
  scene: Scene;
  camera: PerspectiveCamera;
  root: Group;
  asset: Model3DAssetKind;
  setCue: (cue: Model3DCue, dormant: boolean) => void;
  setYaw: (yaw: number) => void;
  setLookTarget: (ndc: Vector2 | null) => void;
  setHover: (part: HitPart | null) => void;
  pulsePat: () => void;
  pulseReset: () => void;
  pick: (ndc: Vector2) => HitPart | null;
  tick: (t: number) => void;
  dispose: () => void;
}
