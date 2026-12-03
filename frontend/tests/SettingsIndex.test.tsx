import { describe, expect, it, vi, beforeEach } from "vitest";
import { render, screen } from "@testing-library/react";

vi.mock("next/navigation", () => ({
  useRouter: () => ({ push: vi.fn() }),
  useSearchParams: () => new URLSearchParams(),
}));

vi.mock("@/hooks/useModels", () => ({
  useModels: () => undefined,
}));

vi.mock("@/lib/stores/faceSkinStore", () => ({
  ensureFaceSkinsLoaded: vi.fn(),
  useFaceSkinStore: (
    sel: (s: { skinId: string; customSkins: [] }) => unknown
  ) => sel({ skinId: "default", customSkins: [] }),
}));

vi.mock("@/lib/stores/llmStore", () => ({
  useLlmStore: (
    sel: (s: {
      loaded: boolean;
      provider: string;
      localModel: string;
      activeId: string;
      cloudEntries: [];
    }) => unknown
  ) =>
    sel({
      loaded: true,
      provider: "ollama",
      localModel: "qwen",
      activeId: "ollama:qwen",
      cloudEntries: [],
    }),
}));

vi.mock("@/components/face/skins", () => ({
  faceSkinById: () => ({ id: "default", name: "春芽" }),
}));

vi.mock("@/lib/theme", () => ({
  THEMES: [{ id: "moss", label: "苔绿" }],
  readStoredThemeId: () => "moss",
}));

import { SettingsIndex } from "@/components/settings/SettingsIndex";

describe("SettingsIndex", () => {
  beforeEach(() => {
    vi.clearAllMocks();
  });

  it("分组展示且无「N 项」Badge", () => {
    render(<SettingsIndex />);
    expect(screen.getByText("我与它")).toBeTruthy();
    expect(screen.getByText("智能")).toBeTruthy();
    expect(screen.getByText("系统")).toBeTruthy();
    expect(screen.queryByText(/项$/)).toBeNull();
  });

  it("形象与模型行带状态摘要", () => {
    render(<SettingsIndex />);
    expect(screen.getByText("春芽 · 苔绿")).toBeTruthy();
    expect(screen.getByText("本地 · qwen")).toBeTruthy();
    expect(
      screen.getByTestId("settings-index-presence").getAttribute("href")
    ).toBe("/settings?section=presence");
  });
});
