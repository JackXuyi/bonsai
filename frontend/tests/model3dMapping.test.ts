import { describe, expect, it } from "vitest";
import { cueForFaceState, hitClip } from "@/components/face/model3d/mapping";

describe("model3d mapping", () => {
  it("未知 state 回落 calm", () => {
    expect(cueForFaceState(null).morph).toBe("morph_calm");
    expect(cueForFaceState("nope").morph).toBe("morph_calm");
  });

  it("thinking 有 think clip", () => {
    expect(cueForFaceState("thinking").clip).toBe("think");
    expect(cueForFaceState("thinking").tint).toMatch(/^#/);
  });

  it("hit 部位映射", () => {
    expect(hitClip("body")).toBe("pat");
    expect(hitClip("head")).toBe("poke");
    expect(hitClip("face")).toBe("poke");
    expect(hitClip("hand")).toBe("greet");
  });
});
