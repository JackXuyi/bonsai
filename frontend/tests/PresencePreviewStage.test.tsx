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
  it("挂载 stage-bleed 舞台与内嵌 hint", () => {
    render(<PresencePreviewStage />);
    const shell = screen.getByTestId("presence-preview");
    expect(shell.className).toContain("stage-bleed");
    expect(shell.querySelector(".stage-bleed-hint")).toBeTruthy();
    expect(screen.getByTestId("model3d-stage")).toBeTruthy();
    expect(screen.getByTestId("presence-stage-hint").textContent).toContain(
      "拖一拖",
    );
  });
});
