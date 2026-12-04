// spec-l6 / v3 P3：离屏烘焙七态证件照。优先定制 GLB，失败占位；再失败 null → PNG。
import type { FaceState } from "@/lib/types";
import { FACE_STATES } from "@/lib/types";
import { cueForFaceState } from "./mapping";
import { tryCreateGlbScene } from "./glbScene";
import {
  canCreateWebGL,
  createPlaceholderScene,
  makeRenderer,
} from "./placeholderScene";
import type { Model3DSceneHandle } from "./sceneHandle";
import { applyStudioCamera, STUDIO } from "./studio";
import { Color } from "three";

const BAKE_SIZE = 128;

async function createBakeHandle(): Promise<Model3DSceneHandle | null> {
  try {
    const glb = await tryCreateGlbScene(1);
    if (glb) return glb;
  } catch {
    /* 回落占位 */
  }
  try {
    return createPlaceholderScene(1, { transparent: false });
  } catch {
    return null;
  }
}

export async function bakeAllFaceFrames(
  size = BAKE_SIZE,
): Promise<Record<FaceState, string> | null> {
  if (typeof document === "undefined" || !canCreateWebGL()) return null;

  const canvas = document.createElement("canvas");
  canvas.width = size;
  canvas.height = size;

  const renderer = makeRenderer(canvas, {
    preserveDrawingBuffer: true,
    pixelRatio: 1,
    alpha: false,
  });
  if (!renderer) return null;

  const handle = await createBakeHandle();
  if (!handle) {
    renderer.dispose();
    return null;
  }

  handle.scene.background = new Color(STUDIO.bakeClear);
  renderer.setSize(size, size, false);
  handle.camera.aspect = 1;
  applyStudioCamera(handle.camera, STUDIO.camera.passport);
  handle.setYaw(STUDIO.defaultYaw);

  const out = {} as Record<FaceState, string>;
  try {
    for (const state of FACE_STATES) {
      const cue = cueForFaceState(state);
      handle.setCue(cue, false);
      handle.setLookTarget(null);
      handle.tick(0.4);
      renderer.render(handle.scene, handle.camera);
      out[state] = canvas.toDataURL("image/png");
    }
  } catch {
    handle.dispose();
    renderer.dispose();
    return null;
  }

  handle.dispose();
  renderer.dispose();
  return out;
}
