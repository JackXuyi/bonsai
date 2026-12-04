import { beforeEach, describe, expect, it } from "vitest";
import {
  bakeCacheSource,
  ensureBakeFrames,
  getBakeFrame,
  resetBakeCacheForTests,
} from "@/components/face/model3d/frameCache";
import { builtinFatfishSrc } from "@/components/face/skins";

describe("frameCache (L6)", () => {
  beforeEach(() => {
    resetBakeCacheForTests();
  });

  it("未烘焙前 getBakeFrame 回落 PNG", () => {
    expect(getBakeFrame("thinking")).toBe(builtinFatfishSrc("thinking"));
    expect(bakeCacheSource()).toBe("png");
  });

  it("jsdom ensureBakeFrames → png 源", async () => {
    const src = await ensureBakeFrames();
    expect(src).toBe("png");
    expect(getBakeFrame("calm")).toBe(builtinFatfishSrc("calm"));
    expect(bakeCacheSource()).toBe("png");
  });
});
