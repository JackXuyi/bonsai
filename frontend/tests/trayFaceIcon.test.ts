import { describe, expect, it, vi, beforeEach } from "vitest";
import {
  decodeDataPngUrl,
  loadPngBytes,
  pushTrayFaceIcon,
} from "@/lib/trayFaceIcon";

const trayMock = vi.fn();

vi.mock("@/lib/commands", async (importOriginal) => {
  const orig = await importOriginal<typeof import("@/lib/commands")>();
  return { ...orig, traySetFaceIcon: (png: number[] | null) => trayMock(png) };
});

vi.mock("@/components/face/model3d/frameCache", () => ({
  ensureBakeFrames: async () => "png" as const,
  getBakeFrame: () =>
    "data:image/png;base64,iVBORw0KGgoAAAANSUhEUgAAAAEAAAABCAYAAAAfFcSJAAAADUlEQVR42mP8z8BQDwAEhQGAhKmMIQAAAABJRU5ErkJggg==",
}));

beforeEach(() => {
  trayMock.mockReset().mockResolvedValue(undefined);
});

describe("trayFaceIcon", () => {
  it("decodeDataPngUrl 解出非空字节", () => {
    const src =
      "data:image/png;base64,iVBORw0KGgoAAAANSUhEUgAAAAEAAAABCAYAAAAfFcSJAAAADUlEQVR42mP8z8BQDwAEhQGAhKmMIQAAAABJRU5ErkJggg==";
    const bytes = decodeDataPngUrl(src);
    expect(bytes).toBeTruthy();
    expect(bytes![0]).toBe(0x89);
    expect(bytes![1]).toBe(0x50);
  });

  it("拒绝非同源 http URL", async () => {
    expect(await loadPngBytes("https://evil.example/x.png")).toBeNull();
  });

  it("pushTrayFaceIcon 发送字节数组", async () => {
    await pushTrayFaceIcon("calm");
    expect(trayMock).toHaveBeenCalledTimes(1);
    const arg = trayMock.mock.calls[0][0] as number[];
    expect(Array.isArray(arg)).toBe(true);
    expect(arg[0]).toBe(0x89);
  });
});
