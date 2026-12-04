import { describe, expect, it } from "vitest";
import { buildFatfishPlaceholder } from "@/components/face/model3d/placeholderMesh";
import { STUDIO } from "@/components/face/model3d/studio";

describe("placeholderMesh (v3 P0)", () => {
  it("组装头/尾/可点网格", () => {
    const fish = buildFatfishPlaceholder();
    expect(fish.head).toBeTruthy();
    expect(fish.tail).toBeTruthy();
    expect(fish.pickables.length).toBeGreaterThan(8);
    const parts = new Set(
      fish.pickables.map((m) => m.userData.hitPart as string),
    );
    expect(parts.has("head")).toBe(true);
    expect(parts.has("face")).toBe(true);
    expect(parts.has("body")).toBe(true);
    fish.applyTint("#9b7bd4", false);
    fish.dispose();
  });

  it("studio 机位常量齐全", () => {
    expect(STUDIO.camera.live.z).toBeGreaterThan(1);
    expect(STUDIO.camera.passport.z).toBeGreaterThan(1);
    expect(STUDIO.defaultYaw).toBeGreaterThan(0);
  });
});
