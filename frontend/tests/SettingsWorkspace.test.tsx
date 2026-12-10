import { describe, expect, it, vi } from "vitest";
import { render, screen } from "@testing-library/react";
import { SettingsWorkspace } from "@/components/settings/SettingsWorkspace";
import { sectionById } from "@/lib/settingsSections";

vi.mock("next/navigation", () => ({
  useRouter: () => ({ push: vi.fn(), replace: vi.fn() }),
  useSearchParams: () => new URLSearchParams("section=presence&tab=look"),
}));

describe("SettingsWorkspace", () => {
  it("渲染左栏分组与右栏标题 / L3", () => {
    const section = sectionById("presence")!;
    render(
      <SettingsWorkspace section={section} tabId="look">
        <div>pane-body</div>
      </SettingsWorkspace>
    );
    expect(screen.getAllByText("我与它").length).toBeGreaterThanOrEqual(1);
    expect(screen.getByTestId("settings-nav-presence")).toBeTruthy();
    expect(screen.getByTestId("settings-nav-policy")).toBeTruthy();
    expect(screen.getByTestId("settings-nav-appearance")).toBeTruthy();
    expect(screen.getByRole("heading", { level: 2, name: "形象" })).toBeTruthy();
    expect(screen.getByTestId("settings-tab-presence-look")).toBeTruthy();
    expect(screen.getByTestId("settings-tab-presence-skin")).toBeTruthy();
    expect(screen.getByText("pane-body")).toBeTruthy();
    expect(screen.getByLabelText("返回对话")).toBeTruthy();
  });
});
