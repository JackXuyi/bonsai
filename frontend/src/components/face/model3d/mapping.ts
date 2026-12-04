// FaceState → 3D 演出名（plan-persona-3d / spec-l0）。一份权威，禁止卡片散落魔法串。
import type { FaceState } from "@/lib/types";
import { FACE_STATES } from "@/lib/types";

export type Model3DClip =
  | "idle"
  | "poke"
  | "pat"
  | "greet"
  | "think"
  | "reset_pose";

export type Model3DMorph =
  | "morph_calm"
  | "morph_focused"
  | "morph_sleepy"
  | "morph_greet"
  | "morph_angry"
  | "morph_think"
  | "morph_proud";

export interface Model3DCue {
  morph: Model3DMorph;
  clip?: Model3DClip;
  /** L0 占位：主色（CSS hex） */
  tint: string;
}

const CUES: Record<FaceState, Model3DCue> = {
  calm: { morph: "morph_calm", clip: "idle", tint: "#5b8def" },
  focused: { morph: "morph_focused", tint: "#3d6fd6" },
  sleepy: { morph: "morph_sleepy", tint: "#7a8bb0" },
  greeted: { morph: "morph_greet", clip: "greet", tint: "#6bcf8e" },
  displeased: { morph: "morph_angry", tint: "#d9785c" },
  thinking: { morph: "morph_think", clip: "think", tint: "#9b7bd4" },
  proud: { morph: "morph_proud", tint: "#e6b84d" },
};

const FALLBACK = CUES.calm;

export function cueForFaceState(state: string | undefined | null): Model3DCue {
  if (state && (FACE_STATES as string[]).includes(state)) {
    return CUES[state as FaceState];
  }
  return FALLBACK;
}

export function hitClip(part: "head" | "body" | "face" | "hand"): Model3DClip {
  if (part === "body") return "pat";
  if (part === "hand") return "greet";
  return "poke";
}
