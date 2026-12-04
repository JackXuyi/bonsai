import { afterEach, describe, expect, it, vi } from "vitest";
import {
  FATFISH_3D,
  FATFISH_3D_MODEL_URL,
  resolveHitPart,
} from "@/components/face/model3d/manifest";
import { probeGlbUrl, tryCreateGlbScene } from "@/components/face/model3d/glbScene";

describe("model3d manifest (L3)", () => {
  it("清单路径与 hit 名稳定", () => {
    expect(FATFISH_3D.modelUrl).toBe(FATFISH_3D_MODEL_URL);
    expect(FATFISH_3D.modelUrl).toMatch(/^\/live3d\/fatfish-3d\/model\.glb$/);
    expect(FATFISH_3D.hitMeshes.body).toBe("HitBody");
    expect(FATFISH_3D.clips.idle).toBe("Armature|Idle");
  });

  it("resolveHitPart 按清单映射", () => {
    expect(resolveHitPart("HitHead", FATFISH_3D.hitMeshes)).toBe("head");
    expect(resolveHitPart("HitBody", FATFISH_3D.hitMeshes)).toBe("body");
    expect(resolveHitPart("Unknown", FATFISH_3D.hitMeshes)).toBeNull();
  });
});

describe("glb probe / load", () => {
  afterEach(() => {
    vi.unstubAllGlobals();
  });

  it("probe 404 → false", async () => {
    vi.stubGlobal(
      "fetch",
      vi.fn().mockResolvedValue({ ok: false, status: 404 }),
    );
    expect(await probeGlbUrl(FATFISH_3D_MODEL_URL)).toBe(false);
  });

  it("缺模 tryCreateGlbScene → null", async () => {
    vi.stubGlobal(
      "fetch",
      vi.fn().mockResolvedValue({ ok: false, status: 404 }),
    );
    expect(await tryCreateGlbScene(1)).toBeNull();
  });
});
