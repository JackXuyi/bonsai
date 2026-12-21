import { fireEvent, render, screen, waitFor } from "@testing-library/react";
import { beforeEach, describe, expect, it, vi } from "vitest";
import { MarketSection } from "@/components/agent/MarketSection";

const marketCatalog = vi.hoisted(() => vi.fn());
const marketInstall = vi.hoisted(() => vi.fn());
const mcpServerToggle = vi.hoisted(() => vi.fn());
const skillToggle = vi.hoisted(() => vi.fn());

vi.mock("@/lib/commands", () => ({
  humanizeAgentError: (e: unknown) => String(e),
  marketCatalog: (...a: unknown[]) => marketCatalog(...a),
  marketInstall: (...a: unknown[]) => marketInstall(...a),
  mcpServerToggle: (...a: unknown[]) => mcpServerToggle(...a),
  skillToggle: (...a: unknown[]) => skillToggle(...a),
}));

describe("MarketSection", () => {
  beforeEach(() => {
    marketCatalog.mockReset();
    marketInstall.mockReset();
    mcpServerToggle.mockReset();
    skillToggle.mockReset();
    marketCatalog.mockResolvedValue({
      catalogItems: [
        {
          id: "skill.note-style",
          kind: "skill",
          name: "笔记口径",
          summary: "短笔记",
          tags: ["writing"],
          risk: "prompt_only",
          version: "2026.12.02",
          publisher: "bonsai-curated",
          homepage: "",
          install: { url: "seed://note-style" },
          state: "not_installed",
          local: null,
        },
        {
          id: "mcp.time",
          kind: "mcp",
          name: "Time",
          summary: "时区",
          tags: [],
          risk: "prompt_only",
          version: "1",
          publisher: "bonsai-curated",
          homepage: "",
          install: { transport: "stdio", command: "npx", args: [] },
          state: "installed_disabled",
          local: { id: "local-1", enabled: false, origin: "market", version: "1" },
        },
      ],
      localOnly: [
        {
          kind: "skill",
          id: "onboarding-notes",
          name: "onboarding-notes",
          enabled: false,
          origin: "manual",
          draft: false,
        },
      ],
      source: "seed",
      fetchedAt: null,
      refreshError: null,
    });
    marketInstall.mockResolvedValue({
      marketId: "skill.note-style",
      kind: "skill",
      localId: "note-style",
      enabled: false,
    });
  });

  it("loads catalog and installs a skill", async () => {
    render(<MarketSection onManage={vi.fn()} />);
    expect(await screen.findByTestId("market-section")).toBeTruthy();
    expect(await screen.findByText("笔记口径")).toBeTruthy();
    const installBtns = await screen.findAllByRole("button", { name: "安装" });
    fireEvent.click(installBtns[0]!);
    await waitFor(() =>
      expect(marketInstall).toHaveBeenCalledWith("skill.note-style", undefined),
    );
  });

  it("shows collapsed local-only summary", async () => {
    render(<MarketSection onManage={vi.fn()} />);
    const summary = await screen.findByText(/本机另有 1 项/);
    expect(summary).toBeTruthy();
    const details = summary.closest("details");
    expect(details).not.toBeNull();
    expect(details?.open).toBe(false);
  });

  it("skills 市场只列未安装项，并隐藏目录标题与状态筛选", async () => {
    render(
      <MarketSection onManage={vi.fn()} kindFilter="skill" embedInPane headerMarket />
    );
    expect(await screen.findByText("笔记口径")).toBeTruthy();
    expect(screen.getByTestId("market-grid")).toBeTruthy();
    expect(screen.getByTestId("market-card")).toBeTruthy();
    expect(screen.queryByTestId("market-row")).toBeNull();
    expect(screen.getByText("writing")).toBeTruthy();
    expect(screen.getByText("bonsai-curated · 2026.12.02")).toBeTruthy();
    expect(screen.queryByText("未安装")).toBeNull();
    expect(screen.queryByText("Skill 目录")).toBeNull();
    expect(screen.queryByRole("button", { name: "未安装" })).toBeNull();
    expect(screen.queryByPlaceholderText("搜索 Skill…")).toBeNull();
    expect(screen.queryByRole("button", { name: "刷新目录" })).toBeNull();
    expect(screen.queryByText(/数据源/)).toBeNull();
  });

  it("skills 市场卡片可安装", async () => {
    render(
      <MarketSection onManage={vi.fn()} kindFilter="skill" embedInPane headerMarket />
    );
    fireEvent.click(await screen.findByRole("button", { name: "安装" }));
    await waitFor(() =>
      expect(marketInstall).toHaveBeenCalledWith("skill.note-style", undefined),
    );
  });

  it("mcp 市场只列未安装项，并隐藏目录标题与状态筛选", async () => {
    marketCatalog.mockResolvedValue({
      catalogItems: [
        {
          id: "mcp.playwright",
          kind: "mcp",
          name: "Playwright",
          summary: "浏览器",
          tags: [],
          risk: "remote",
          version: "1",
          publisher: "bonsai-curated",
          homepage: "",
          install: { transport: "stdio", command: "npx", args: [] },
          state: "not_installed",
          local: null,
        },
        {
          id: "mcp.time",
          kind: "mcp",
          name: "Time",
          summary: "时区",
          tags: [],
          risk: "prompt_only",
          version: "1",
          publisher: "bonsai-curated",
          homepage: "",
          install: { transport: "stdio", command: "npx", args: [] },
          state: "installed_disabled",
          local: { id: "local-1", enabled: false, origin: "market", version: "1" },
        },
      ],
      localOnly: [],
      source: "seed",
      fetchedAt: null,
      refreshError: null,
    });
    render(
      <MarketSection onManage={vi.fn()} kindFilter="mcp" embedInPane headerMarket />
    );
    expect(await screen.findByText("Playwright")).toBeTruthy();
    expect(screen.getByTestId("market-grid")).toBeTruthy();
    expect(screen.getByText("外部服务")).toBeTruthy();
    expect(screen.queryByText("Time")).toBeNull();
    expect(screen.queryByText("MCP 目录")).toBeNull();
    expect(screen.queryByRole("button", { name: "未安装" })).toBeNull();
    expect(screen.queryByPlaceholderText("搜索 MCP…")).toBeNull();
    expect(screen.queryByRole("button", { name: "刷新目录" })).toBeNull();
    expect(screen.queryByText(/数据源/)).toBeNull();
  });

  it("mcp 市场不展示本机扫描入口", async () => {
    marketCatalog.mockResolvedValue({
      catalogItems: [
        {
          id: "mcp.playwright",
          kind: "mcp",
          name: "Playwright",
          summary: "浏览器",
          tags: [],
          risk: "prompt_only",
          version: "1",
          publisher: "bonsai-curated",
          homepage: "",
          install: { transport: "stdio", command: "npx", args: [] },
          state: "not_installed",
          local: null,
        },
        {
          id: "mcp.cursor-local",
          kind: "mcp",
          name: "本机已有 MCP",
          summary: "从 Cursor / Claude / VS Code 配置扫描导入",
          tags: ["discover", "local"],
          risk: "ask_write",
          version: "1",
          publisher: "bonsai-curated",
          homepage: "",
          install: { discoverHint: true },
          state: "not_installed",
          local: null,
        },
      ],
      localOnly: [],
      source: "seed",
      fetchedAt: null,
      refreshError: null,
    });
    render(
      <MarketSection onManage={vi.fn()} kindFilter="mcp" embedInPane headerMarket />
    );
    expect(await screen.findByText("Playwright")).toBeTruthy();
    expect(screen.queryByText("本机已有 MCP")).toBeNull();
    expect(screen.queryByRole("button", { name: "去扫描" })).toBeNull();
  });

  it("kindFilter 只展示对应 kind 且隐藏 kind 切换", async () => {
    render(<MarketSection onManage={vi.fn()} kindFilter="mcp" />);
    expect(await screen.findByText("MCP 目录")).toBeTruthy();
    expect(await screen.findByText("Time")).toBeTruthy();
    expect(screen.queryByText("笔记口径")).toBeNull();
    expect(screen.queryByRole("button", { name: "全部" })).toBeNull();
    expect(screen.queryByText(/本机另有/)).toBeNull();
    expect(screen.getByRole("button", { name: "刷新目录" })).toBeTruthy();
    expect(screen.getByText(/数据源/)).toBeTruthy();
  });
});
