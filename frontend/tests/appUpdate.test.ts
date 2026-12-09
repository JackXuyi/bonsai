import { describe, expect, it } from "vitest";
import { formatBytes, formatUpdateError, RELEASES_URL } from "@/lib/appUpdate";

describe("appUpdate helpers", () => {
  it("RELEASES_URL 指向公开仓库 Releases", () => {
    expect(RELEASES_URL).toBe("https://github.com/JackXuyi/bonsai/releases");
  });

  it("formatBytes 覆盖量级", () => {
    expect(formatBytes(512)).toBe("512 B");
    expect(formatBytes(2048)).toBe("2.0 KB");
    expect(formatBytes(3 * 1024 * 1024)).toBe("3.0 MB");
  });

  it("formatUpdateError 映射网络与签名失败", () => {
    expect(formatUpdateError(new Error("network unreachable"))).toMatch(/网络/);
    expect(formatUpdateError(new Error("bad signature"))).toMatch(/签名/);
    expect(formatUpdateError("")).toBe("检查更新失败");
  });
});
