import { describe, expect, it } from "vitest";
import { applyStudioCamera, STUDIO } from "@/components/face/model3d/studio";

describe("studio", () => {
  it("含 live / pet / passport 机位", () => {
    expect(STUDIO.camera.live.z).toBeGreaterThan(STUDIO.camera.pet.z);
    expect(STUDIO.camera.pet.y).toBeGreaterThan(STUDIO.camera.live.y);
    expect(STUDIO.camera.passport.z).toBeGreaterThan(0);
  });

  it("applyStudioCamera 写入 position + lookAt", () => {
    const calls: number[][] = [];
    const camera = {
      position: {
        set(x: number, y: number, z: number) {
          calls.push([x, y, z]);
        },
      },
      lookAt(x: number, y: number, z: number) {
        calls.push([x, y, z]);
      },
      updateProjectionMatrix() {
        calls.push([1]);
      },
    };
    applyStudioCamera(camera, STUDIO.camera.pet);
    expect(calls[0]).toEqual([
      STUDIO.camera.pet.x,
      STUDIO.camera.pet.y,
      STUDIO.camera.pet.z,
    ]);
    expect(calls[1]).toEqual([0, STUDIO.camera.pet.lookY, 0]);
    expect(calls[2]).toEqual([1]);
  });
});
