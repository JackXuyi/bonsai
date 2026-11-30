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

vi.mock("@/components/face/PokeFace", () => ({
  PokeFace: ({ stateOverride }: { stateOverride?: string }) => (
    <div data-testid="poke-face" data-state={stateOverride} />
  ),
}));

import { AssistantPresence } from "@/components/chat/AssistantPresence";
import { usePersonaStore } from "@/lib/stores/personaStore";

describe("AssistantPresence", () => {
  it("展示配置名与头像槽", () => {
    usePersonaStore.setState({ name: "大肥鱼", loaded: true });
    render(
      <AssistantPresence faceState="thinking">
        <div>气泡</div>
      </AssistantPresence>
    );
    expect(screen.getByTestId("assistant-presence")).toBeTruthy();
    expect(screen.getByText("大肥鱼")).toBeTruthy();
    expect(screen.getByTestId("poke-face").getAttribute("data-state")).toBe(
      "thinking"
    );
  });
});
