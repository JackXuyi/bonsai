// spec-l6：离屏烘焙七态证件照。成功返回 dataURL 表；失败 null（走 PNG 回落）。
import type { FaceState } from "@/lib/types";
import { FACE_STATES } from "@/lib/types";
import { cueForFaceState } from "./mapping";
import {
  canCreateWebGL,
  createPlaceholderScene,
  makeRenderer,
} from "./placeholderScene";
import { STUDIO } from "./studio";
import { Color } from "three";

const BAKE_SIZE = 128;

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

  let handle;
  try {
    handle = createPlaceholderScene(1, { transparent: false });
  } catch {
    renderer.dispose();
    return null;
  }

  handle.scene.background = new Color(STUDIO.bakeClear);
  renderer.setSize(size, size, false);
  handle.camera.aspect = 1;
  handle.camera.updateProjectionMatrix();
  const pass = STUDIO.camera.passport;
  handle.camera.position.set(pass.x, pass.y, pass.z);
  handle.camera.lookAt(0, pass.lookY, 0);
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
