import { describe, expect, it, vi } from "vitest";
import { render, screen } from "@testing-library/react";

vi.mock("@tauri-apps/api/core", () => ({
  convertFileSrc: (p: string) => `asset://${p}`,
}));

vi.mock("@/lib/commands", async (importOriginal) => {
  const orig = await importOriginal<typeof import("@/lib/commands")>();
  return { ...orig, facePoke: vi.fn() };
});

import { PresencePreviewStage } from "@/components/settings/PresencePreviewStage";

describe("PresencePreviewStage", () => {
  it("挂载 stage-bleed 舞台与文档流 hint（不绝对叠字）", () => {
    render(<PresencePreviewStage />);
    const shell = screen.getByTestId("presence-preview");
    expect(shell.className).toContain("stage-bleed");
    expect(shell.className).toContain("overflow-visible");
    expect(shell.className).toContain("min-h-");
    const hint = screen.getByTestId("presence-stage-hint");
    expect(hint.className).toContain("stage-bleed-hint");
    expect(hint.className).toContain("relative");
    expect(hint.className).not.toContain("absolute");
    expect(screen.getByTestId("model3d-stage")).toBeTruthy();
    expect(hint.textContent).toContain("打招呼");
  });
});
