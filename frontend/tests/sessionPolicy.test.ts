import { describe, expect, it } from "vitest";
import { presetChoices, showSessionAllow } from "@/lib/sessionPolicy";

describe("sessionPolicy", () => {
  it("shell_exec 不提供本会话允许", () => {
    expect(showSessionAllow("shell_exec")).toBe(false);
    expect(showSessionAllow("fs_write")).toBe(true);
  });

  it("预设只有标准和只读", () => {
    expect(presetChoices().map((c) => c.id)).toEqual(["standard", "read_only"]);
  });
});
