// 定制大肥鱼 3D 清单权威（spec-l3）。交付物须对齐字段；前端禁止散落魔法路径。
import type { FaceState } from "@/lib/types";
import type { Model3DClip, Model3DMorph } from "./mapping";
import type { HitPart } from "./sceneHandle";

export const FATFISH_3D_ID = "fatfish-3d";

/** 静态资源根（Next public / Tauri 同源）。 */
export const FATFISH_3D_BASE = "/live3d/fatfish-3d";

export const FATFISH_3D_MODEL_URL = `${FATFISH_3D_BASE}/model.glb`;

export interface Model3DManifest {
  id: string;
  name: string;
  modelUrl: string;
  /** glTF 网格名 → hit 部位；缺省则整模可点 body */
  hitMeshes: Partial<Record<HitPart, string>>;
  /** 头骨 / 头组 Object3D 名，供 lookAt */
  headNode?: string;
  clips: Partial<Record<Model3DClip, string>>;
  morphs: Partial<Record<FaceState, Model3DMorph | string>>;
}

/** 交付约定默认名；定制可改此表一处。 */
export const FATFISH_3D: Model3DManifest = {
  id: FATFISH_3D_ID,
  name: "大肥鱼",
  modelUrl: FATFISH_3D_MODEL_URL,
  hitMeshes: {
    head: "HitHead",
    face: "HitFace",
    body: "HitBody",
  },
  /** 过渡模为 Mixamo 头骨；定制大肥鱼到位后改回 Head / Hit* */
  headNode: "mixamorig:Head",
  clips: {
    idle: "Armature|Idle",
    poke: "poke",
    pat: "pat",
    greet: "greet",
    think: "think",
    reset_pose: "reset_pose",
  },
  morphs: {
    calm: "morph_calm",
    focused: "morph_focused",
    sleepy: "morph_sleepy",
    greeted: "morph_greet",
    displeased: "morph_angry",
    thinking: "morph_think",
    proud: "morph_proud",
  },
};

export function resolveHitPart(
  meshName: string,
  hitMeshes: Partial<Record<HitPart, string>>,
): HitPart | null {
  for (const part of ["head", "face", "body"] as HitPart[]) {
    if (hitMeshes[part] === meshName) return part;
  }
  return null;
}
