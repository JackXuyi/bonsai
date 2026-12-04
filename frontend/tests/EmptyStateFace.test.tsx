import { describe, expect, it, vi } from "vitest";
import { render, screen } from "@testing-library/react";

vi.mock("@tauri-apps/api/core", () => ({
  convertFileSrc: (p: string) => `asset://${p}`,
}));

vi.mock("@/lib/commands", async (importOriginal) => {
  const orig = await importOriginal<typeof import("@/lib/commands")>();
  return { ...orig, facePoke: vi.fn() };
});

import { EmptyStateFace } from "@/components/chat/EmptyStateFace";

describe("EmptyStateFace", () => {
  it("挂载 Live Stage（无 WebGL 则 PokeFace 回落）", () => {
    render(<EmptyStateFace />);
    expect(screen.getByTestId("empty-state-face")).toBeTruthy();
    const stage = screen.getByTestId("model3d-stage");
    const mode = stage.getAttribute("data-mode");
    expect(mode === "webgl" || mode === "fallback").toBe(true);
    expect(stage.getAttribute("data-dormant")).toMatch(/true|false/);
  });
});
