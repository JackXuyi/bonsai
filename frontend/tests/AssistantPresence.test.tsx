import { describe, expect, it, vi } from "vitest";
import { render, screen } from "@testing-library/react";

vi.hoisted(() => {
  Object.defineProperty(window, "__TAURI_INTERNALS__", {
    value: { invoke: () => Promise.resolve(null) },
    writable: true,
  });
});

vi.mock("@/lib/tauriListen", () => ({
  useTauriEvent: () => undefined,
}));

import { AssistantPresence } from "@/components/chat/AssistantPresence";
import { usePersonaStore } from "@/lib/stores/personaStore";

describe("AssistantPresence", () => {
  it("展示配置名与烘焙头像槽", () => {
    usePersonaStore.setState({ name: "大肥鱼", loaded: true });
    render(
      <AssistantPresence faceState="thinking">
        <div>气泡</div>
      </AssistantPresence>,
    );
    expect(screen.getByTestId("assistant-presence")).toBeTruthy();
    expect(screen.getByText("大肥鱼")).toBeTruthy();
    const bmp = screen.getByTestId("face-bitmap");
    expect(bmp.getAttribute("data-face")).toBe("thinking");
    expect(bmp.getAttribute("data-size")).toBe("msg");
    expect(bmp.tagName.toLowerCase()).toBe("img");
  });
});
