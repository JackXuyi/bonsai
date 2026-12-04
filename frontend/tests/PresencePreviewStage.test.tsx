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
  it("挂载 model3d 舞台与 hint", () => {
    render(<PresencePreviewStage />);
    expect(screen.getByTestId("presence-preview")).toBeTruthy();
    expect(screen.getByTestId("model3d-stage")).toBeTruthy();
    expect(screen.getByTestId("presence-stage-hint").textContent).toContain(
      "拖一拖",
    );
  });
});
