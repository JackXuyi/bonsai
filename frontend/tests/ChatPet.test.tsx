import { describe, expect, it, vi } from "vitest";
import { render, screen } from "@testing-library/react";

vi.mock("@tauri-apps/api/core", () => ({
  convertFileSrc: (p: string) => `asset://${p}`,
}));

vi.mock("@/lib/commands", async (importOriginal) => {
  const orig = await importOriginal<typeof import("@/lib/commands")>();
  return { ...orig, facePoke: vi.fn() };
});

import { ChatPet } from "@/components/chat/ChatPet";

describe("ChatPet", () => {
  it("挂载 model3d pet 舞台", () => {
    render(<ChatPet chatting={false} />);
    expect(screen.getByTestId("chat-pet")).toBeTruthy();
    const stage = screen.getByTestId("model3d-stage");
    const mode = stage.getAttribute("data-mode");
    expect(mode === "webgl" || mode === "fallback").toBe(true);
    if (mode === "webgl") {
      expect(stage.getAttribute("data-interact")).toBe("pet");
    } else {
      expect(stage.querySelector("button.face-md")).toBeTruthy();
    }
  });

  it("chatting 时 face 为 thinking", () => {
    render(<ChatPet chatting />);
    expect(screen.getByTestId("model3d-stage").getAttribute("data-face")).toBe(
      "thinking",
    );
  });
});
