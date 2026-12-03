import { describe, expect, it } from "vitest";
import { isImeKey, shouldBlockSubmit } from "@/lib/ime";

describe("shouldBlockSubmit", () => {
  it("中文 IME 组合中的 Enter 不发送", () => {
    expect(shouldBlockSubmit(true, "Enter", false)).toBe(true);
  });

  it("IME keyCode 229 的 Enter 不发送（isComposing 已 false）", () => {
    expect(shouldBlockSubmit(false, "Enter", false, 229)).toBe(true);
  });

  it("普通 Enter 发送", () => {
    expect(shouldBlockSubmit(false, "Enter", false)).toBe(false);
    expect(shouldBlockSubmit(false, "Enter", false, 13)).toBe(false);
  });

  it("Shift+Enter 换行", () => {
    expect(shouldBlockSubmit(false, "Enter", true)).toBe(true);
  });

  it("非 Enter 不触发提交路径", () => {
    expect(shouldBlockSubmit(false, "a", false)).toBe(true);
  });
});

describe("isImeKey", () => {
  it("组字中或 keyCode 229 视为 IME", () => {
    expect(isImeKey(true, 13)).toBe(true);
    expect(isImeKey(false, 229)).toBe(true);
    expect(isImeKey(false, 13)).toBe(false);
  });
});
