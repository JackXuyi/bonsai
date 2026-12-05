import { describe, expect, it } from "vitest";
import {
  formatMcpCacheAt,
  mcpRowStatusLabel,
  mcpStatusLabel,
} from "@/components/agent/mcpStatus";

describe("mcpStatus", () => {
  it("unifies row labels with enabled gate", () => {
    expect(mcpRowStatusLabel("ready", false)).toBe("未启用");
    expect(mcpRowStatusLabel("ready", true)).toBe("就绪");
    expect(mcpRowStatusLabel("error", true)).toBe("异常");
    expect(mcpStatusLabel("connecting")).toBe("连接中");
  });

  it("formats cache timestamps compactly", () => {
    const s = formatMcpCacheAt("2026-12-05T10:08:00.000Z");
    expect(s).toMatch(/\d{2}-\d{2} \d{2}:\d{2}/);
    expect(formatMcpCacheAt(null)).toBeNull();
  });
});
