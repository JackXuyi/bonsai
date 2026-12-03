import { describe, expect, it, vi } from "vitest";
import { renderHook } from "@testing-library/react";
import { useEscapeKey } from "@/hooks/useEscapeKey";

describe("useEscapeKey", () => {
  it("active 时 Escape 触发回调", () => {
    const onEscape = vi.fn();
    renderHook(() => useEscapeKey(true, onEscape));
    window.dispatchEvent(new KeyboardEvent("keydown", { key: "Escape" }));
    expect(onEscape).toHaveBeenCalledTimes(1);
  });

  it("inactive 时不触发", () => {
    const onEscape = vi.fn();
    renderHook(() => useEscapeKey(false, onEscape));
    window.dispatchEvent(new KeyboardEvent("keydown", { key: "Escape" }));
    expect(onEscape).not.toHaveBeenCalled();
  });
});
