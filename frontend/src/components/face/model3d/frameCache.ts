// spec-l6：FaceState → 位图 URL 缓存。消息滚动只读，不触发 GL。
import type { FaceState } from "@/lib/types";
import { FACE_STATES } from "@/lib/types";
import { builtinFatfishSrc } from "@/components/face/skins";
import { bakeAllFaceFrames } from "./bake";
import { PERSONA_3D_SHELVED } from "./persona3dFlags";

export type BakeSource = "pending" | "bake" | "png";

/** 占位造型 / 搁置策略变更时递增，避免旧 bake 帧残留。 */
export const BAKE_CACHE_VERSION = "v6-png-shelf";

const frames = new Map<FaceState, string>();
let source: BakeSource = "pending";
let inflight: Promise<BakeSource> | null = null;
let completedVersion: string | null = null;

function seedPng() {
  for (const s of FACE_STATES) {
    frames.set(s, builtinFatfishSrc(s));
  }
  if (source === "pending") source = "png";
}

/** 同步取帧；未 ensure 前也会 PNG 兜底。 */
export function getBakeFrame(state: FaceState): string {
  if (!frames.size) seedPng();
  return frames.get(state) ?? builtinFatfishSrc(state);
}

export function bakeCacheSource(): BakeSource {
  return source;
}

/** 一次性尝试 WebGL 烘焙；失败整表 PNG。可重复调用，共享同一 Promise。 */
export function ensureBakeFrames(): Promise<BakeSource> {
  if (completedVersion === BAKE_CACHE_VERSION && source !== "pending") {
    return Promise.resolve(source);
  }
  if (inflight) return inflight;

  inflight = (async () => {
    seedPng();
    // 3D 暂搁：消息头像 / 托盘只用 fatfish PNG，不跑 bake。
    if (PERSONA_3D_SHELVED) {
      source = "png";
      completedVersion = BAKE_CACHE_VERSION;
      return source;
    }
    try {
      const baked = await bakeAllFaceFrames();
      if (baked) {
        for (const s of FACE_STATES) {
          if (baked[s]) frames.set(s, baked[s]);
        }
        source = "bake";
      } else {
        source = "png";
      }
    } catch {
      source = "png";
    }
    completedVersion = BAKE_CACHE_VERSION;
    return source;
  })();

  return inflight;
}

/** 测试用：重置缓存。 */
export function resetBakeCacheForTests() {
  frames.clear();
  source = "pending";
  inflight = null;
  completedVersion = null;
}
