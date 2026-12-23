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

  it("页头只留分区标题，不渲染说明图标和说明文字", () => {
    const section = sectionById("presence")!;
    render(
      <SettingsWorkspace section={section} tabId="look">
        <div>pane-body</div>
      </SettingsWorkspace>
    );
    expect(screen.getByRole("heading", { level: 2, name: "形象" })).toBeTruthy();
    expect(screen.queryByRole("button", { name: "了解这个分区" })).toBeNull();
    expect(screen.queryByText(section.blurb)).toBeNull();
  });

  it("Skill 页头是五枚 tab 和搜索，左栏仍是一项 Skill", () => {
    const section = sectionById("skill")!;
    render(
      <SettingsWorkspace section={section} tabId="all">
        <div>skill-body</div>
      </SettingsWorkspace>
    );
    expect(screen.getByTestId("settings-nav-skill")).toBeTruthy();
    expect(screen.queryByRole("heading", { level: 2, name: "Skill" })).toBeNull();
    expect(screen.getByRole("tablist", { name: "Skill" })).toBeTruthy();
    expect(screen.getByTestId("settings-tab-skill-all").textContent).toBe("全部");
    expect(screen.getByTestId("settings-tab-skill-enabled").textContent).toBe("已启用");
    expect(screen.getByTestId("settings-tab-skill-installed").textContent).toBe("已安装");
    expect(screen.getByTestId("settings-tab-skill-market").textContent).toBe("skills 市场");
    expect(screen.getByTestId("settings-tab-skill-inbox").textContent).toBe("待处理");
    expect(screen.queryByText("目录")).toBeNull();
    expect(screen.queryByRole("button", { name: "了解这个分区" })).toBeNull();
    expect(screen.getByTestId("skill-pane-search")).toBeTruthy();
    expect(screen.getByText("skill-body")).toBeTruthy();
  });

  it("MCP 页头是五枚 tab 和搜索，左栏仍是一项 MCP", () => {
    const section = sectionById("mcp")!;
    render(
      <SettingsWorkspace section={section} tabId="all">
        <div>mcp-body</div>
      </SettingsWorkspace>
    );
    expect(screen.getByTestId("settings-nav-mcp")).toBeTruthy();
    expect(screen.queryByRole("heading", { level: 2, name: "MCP" })).toBeNull();
    expect(screen.getByRole("tablist", { name: "MCP" })).toBeTruthy();
    expect(screen.getByTestId("settings-tab-mcp-all").textContent).toBe("全部");
    expect(screen.getByTestId("settings-tab-mcp-enabled").textContent).toBe("已启用");
    expect(screen.getByTestId("settings-tab-mcp-installed").textContent).toBe("已安装");
    expect(screen.getByTestId("settings-tab-mcp-market").textContent).toBe("mcp 市场");
    expect(screen.getByTestId("settings-tab-mcp-logs").textContent).toBe("日志");
    expect(screen.queryByText("目录")).toBeNull();
    expect(screen.queryByRole("button", { name: "了解这个分区" })).toBeNull();
    expect(screen.getByTestId("mcp-pane-search")).toBeTruthy();
    expect(screen.getByText("mcp-body")).toBeTruthy();
  });

  it("窄窗 chips 会把当前分区滚进可视区", () => {
    const scrollIntoView = vi.fn();
    HTMLElement.prototype.scrollIntoView = scrollIntoView;
    const section = sectionById("about")!;
    render(
      <SettingsWorkspace section={section} tabId="update">
        <div>about-body</div>
      </SettingsWorkspace>
    );
    expect(screen.getByTestId("settings-chip-about").getAttribute("aria-pressed")).toBe(
      "true"
    );
    expect(scrollIntoView).toHaveBeenCalled();
  });

  it("单 Tab 分区不渲染 L3 条", () => {
    const section = sectionById("appearance")!;
    render(
      <SettingsWorkspace section={section} tabId="theme">
        <div>theme-body</div>
      </SettingsWorkspace>
    );
    expect(screen.queryByRole("tablist", { name: "三级" })).toBeNull();
    expect(screen.getByText("theme-body")).toBeTruthy();
  });
});
