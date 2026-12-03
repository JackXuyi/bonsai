import { describe, expect, it, vi, beforeEach } from "vitest";
import { fireEvent, render, screen } from "@testing-library/react";

const setModelTab = vi.fn();

vi.mock("@/hooks/useModels", () => ({
  useModels: () => undefined,
}));

vi.mock("@/lib/stores/llmStore", () => ({
  useLlmStore: (
    sel: (s: {
      modelTab: "local" | "cloud";
      setModelTab: typeof setModelTab;
      provider: string;
      backgroundLocalOnly: boolean;
      setBackgroundLocalOnly: () => void;
    }) => unknown
  ) =>
    sel({
      modelTab: "local",
      setModelTab,
      provider: "ollama",
      backgroundLocalOnly: true,
      setBackgroundLocalOnly: vi.fn(),
    }),
}));

vi.mock("@/components/settings/LocalModelPane", () => ({
  LocalModelPane: () => <div data-testid="local-pane" />,
}));

vi.mock("@/components/settings/CloudSection", () => ({
  CloudSection: () => <div data-testid="cloud-pane" />,
}));

import { ModelSection } from "@/components/settings/ModelSection";

describe("ModelSection tabs a11y", () => {
  beforeEach(() => {
    setModelTab.mockClear();
  });

  it("tab 带 aria-controls，方向键切换", () => {
    render(<ModelSection />);
    const local = screen.getByRole("tab", { name: "本地" });
    const cloud = screen.getByRole("tab", { name: "云端" });
    expect(local.getAttribute("aria-controls")).toBe("settings-model-panel-local");
    expect(cloud.getAttribute("aria-selected")).toBe("false");
    fireEvent.keyDown(local, { key: "ArrowRight" });
    expect(setModelTab).toHaveBeenCalledWith("cloud");
  });
});
