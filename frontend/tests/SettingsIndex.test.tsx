import { describe, expect, it, vi } from "vitest";
import { render, screen } from "@testing-library/react";
import { SettingsNavRail } from "@/components/settings/SettingsNavRail";

vi.mock("next/navigation", () => ({
  useRouter: () => ({ push: vi.fn(), replace: vi.fn() }),
}));

describe("SettingsNavRail", () => {
  it("四组二级链接与当前 section", () => {
    render(<SettingsNavRail sectionId="model" />);
    expect(screen.getByText("我与它")).toBeTruthy();
    expect(screen.getByText("智能")).toBeTruthy();
    expect(screen.getByText("权限与安全")).toBeTruthy();
    expect(screen.getByText("系统")).toBeTruthy();
    expect(
      screen.getByTestId("settings-nav-model").getAttribute("aria-current")
    ).toBe("page");
    expect(screen.getByTestId("settings-nav-model").getAttribute("href")).toBe(
      "/settings?section=model&tab=local"
    );
    expect(screen.getByTestId("settings-nav-appearance").getAttribute("href")).toBe(
      "/settings?section=appearance&tab=theme"
    );
  });
});
