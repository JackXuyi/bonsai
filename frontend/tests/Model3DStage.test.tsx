import { beforeEach, describe, expect, it, vi } from "vitest";
import { render, screen, waitFor } from "@testing-library/react";

vi.mock("@tauri-apps/api/core", () => ({
  convertFileSrc: (p: string) => `asset://${p}`,
}));

vi.mock("@/lib/commands", async (importOriginal) => {
  const orig = await importOriginal<typeof import("@/lib/commands")>();
  return { ...orig, facePoke: vi.fn() };
});

import { Model3DStage } from "@/components/face/model3d/Model3DStage";
import {
  PersonaPresenceStage,
  PERSONA_3D_HINT_KEY,
} from "@/components/settings/PersonaPresenceStage";

describe("Model3DStage", () => {
  it("forceFallback 时渲染 PokeFace", () => {
    render(<Model3DStage forceFallback />);
    const stage = screen.getByTestId("model3d-stage");
    expect(stage.getAttribute("data-mode")).toBe("fallback");
    expect(stage.querySelector("button.face")).toBeTruthy();
  });

  it("lg 默认 stage 交互（jsdom 无 WebGL 则回落）", () => {
    render(<Model3DStage size="lg" />);
    const stage = screen.getByTestId("model3d-stage");
    const mode = stage.getAttribute("data-mode");
    if (mode === "webgl") {
      expect(stage.getAttribute("data-interact")).toBe("stage");
    } else {
      expect(mode).toBe("fallback");
    }
  });
});

describe("PersonaPresenceStage", () => {
  beforeEach(() => {
    localStorage.removeItem(PERSONA_3D_HINT_KEY);
  });

  it("挂载 stage-bleed 壳 + 首次 hint", async () => {
    render(<PersonaPresenceStage />);
    const shell = screen.getByTestId("persona-presence-stage");
    expect(shell.className).toContain("stage-bleed");
    expect(shell.querySelector(".stage-bleed-hint")).toBeTruthy();
    await waitFor(() => {
      expect(screen.getByTestId("persona-stage-hint").textContent).toContain(
        "双击回正",
      );
    });
    expect(localStorage.getItem(PERSONA_3D_HINT_KEY)).toBe("1");
  });

  it("再次进入用常驻 hint", () => {
    localStorage.setItem(PERSONA_3D_HINT_KEY, "1");
    render(<PersonaPresenceStage />);
    expect(screen.getByTestId("persona-stage-hint").textContent).toContain(
      "跟它打招呼",
    );
    expect(screen.getByTestId("persona-stage-hint").textContent).not.toContain(
      "双击回正",
    );
  });
});
