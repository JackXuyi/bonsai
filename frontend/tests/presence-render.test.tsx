import { beforeEach, describe, expect, it, vi } from "vitest";
import { render, screen } from "@testing-library/react";

vi.mock("next/navigation", () => ({
  useRouter: () => ({ replace: vi.fn(), push: vi.fn() }),
  usePathname: () => "/settings",
  useSearchParams: () => new URLSearchParams("section=presence"),
}));

vi.mock("@tauri-apps/api/core", () => ({
  convertFileSrc: (p: string) => `asset://${p}`,
}));

vi.mock("@/lib/commands", async (importOriginal) => {
  const orig = await importOriginal<typeof import("@/lib/commands")>();
  return {
    ...orig,
    facePoke: vi.fn(),
    facePreview: vi.fn(),
    proactiveFrequencyGet: vi.fn(async () => "default"),
    proactiveFrequencySet: vi.fn(),
  };
});

import { SettingsSectionView } from "@/components/settings/SettingsSectionView";
import { DEFAULT_SKIN } from "@/components/face/skins";
import { useFaceSkinStore } from "@/lib/stores/faceSkinStore";

beforeEach(() => {
  useFaceSkinStore.setState({ skinId: DEFAULT_SKIN, customSkins: [], baseDir: null });
});

describe("presence preview", () => {
  it("形象预览区渲染大脸与提示文案", () => {
    render(<SettingsSectionView sectionId="presence" />);
    const preview = screen.getByTestId("presence-preview");
    expect(preview.className).toContain("settings-panel-stage");
    expect(preview.querySelector("button.face.face-lg")).toBeTruthy();
    expect(preview.querySelector("img")?.getAttribute("src")).toBe(
      "/skins/fatfish/calm.png",
    );
    expect(preview.textContent).toMatch(/打招呼/);
  });
});
