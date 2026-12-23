import { cleanup, fireEvent, render, screen, within } from "@testing-library/react";
import { afterEach, describe, expect, it } from "vitest";
import { SessionStatsStrip } from "@/components/chat/SessionStatsStrip";
import { EMPTY_SESSION_STATS } from "@/lib/sessionStats";
import { useSessionStatsStore } from "@/lib/stores/useSessionStatsStore";

afterEach(() => {
  cleanup();
  useSessionStatsStore.setState({
    sessionId: null,
    stats: EMPTY_SESSION_STATS,
    loaded: false,
    enabled: true,
    error: null,
  });
});

describe("SessionStatsStrip", () => {
  it("renders nothing when session has no turns", () => {
    const { container } = render(<SessionStatsStrip />);
    expect(container.firstChild).toBeNull();
  });

  it("shows rounds/steps and context; opens popover", () => {
    useSessionStatsStore.setState({
      sessionId: "s1",
      loaded: true,
      stats: {
        ...EMPTY_SESSION_STATS,
        turns: 1,
        steps: 24,
        llmMs: 20 * 60_000 + 8_000,
        toolMs: 2 * 60_000 + 29_000,
        contextPct: 13,
      },
    });
    render(<SessionStatsStrip />);
    expect(screen.getByText("1 轮 24 步")).toBeTruthy();
    expect(screen.getByText("13%")).toBeTruthy();
    expect(screen.queryByText("缓存命中")).toBeNull();

    fireEvent.click(screen.getByTitle("会话统计"));
    expect(screen.getByRole("dialog", { name: "会话统计" })).toBeTruthy();
    expect(screen.getByText("模型用时")).toBeTruthy();
    expect(screen.getByText("20 分 8 秒")).toBeTruthy();
    expect(screen.getByText("工具调用用时")).toBeTruthy();
    expect(screen.getByText("2 分 29 秒")).toBeTruthy();
    expect(screen.getAllByText("—").length).toBeGreaterThanOrEqual(2);
    const arc = document.querySelector(".session-stats-ring-arc");
    expect(arc?.getAttribute("stroke-dasharray")).toBe("13 100");
  });

  it("hides the strip when the setting is off", () => {
    useSessionStatsStore.setState({
      sessionId: "s1",
      loaded: true,
      enabled: false,
      stats: { ...EMPTY_SESSION_STATS, turns: 2, steps: 4 },
    });
    const { container } = render(<SessionStatsStrip />);
    expect(container.firstChild).toBeNull();
  });

  it("shows a stable error when hydrate failed on an empty snapshot", () => {
    useSessionStatsStore.setState({
      sessionId: "s1",
      loaded: true,
      enabled: true,
      error: "session_stats_get: locked",
      stats: EMPTY_SESSION_STATS,
    });
    render(<SessionStatsStrip />);
    expect(screen.getByRole("status").textContent).toBe("统计暂时读不到");
    expect(screen.queryByText("session_stats_get: locked")).toBeNull();
  });

  it("opens the token usage popover with exact buckets", () => {
    useSessionStatsStore.setState({
      sessionId: "s1",
      loaded: true,
      enabled: true,
      error: null,
      stats: {
        ...EMPTY_SESSION_STATS,
        turns: 1,
        steps: 3,
        promptTokens: 19_874_481,
        completionTokens: 75_096,
        cacheRead: 19_719_552,
        cacheHitRate: 0.9922,
      },
    });
    render(<SessionStatsStrip />);
    expect(screen.getByText("19.9M tok · 缓存命中 99%")).toBeTruthy();

    fireEvent.click(screen.getByTitle("Token 用量"));
    const dialog = screen.getByRole("dialog", { name: "Token 用量" });
    expect(within(dialog).getByText("19,949,577 tok")).toBeTruthy();
    expect(within(dialog).getByText("缓存命中")).toBeTruthy();
    expect(within(dialog).getByText("99%")).toBeTruthy();
    expect(within(dialog).getByText("未缓存输入")).toBeTruthy();
    expect(within(dialog).getByText("154,929 tok")).toBeTruthy();
    expect(within(dialog).getByText("缓存读取")).toBeTruthy();
    expect(within(dialog).getByText("19,719,552 tok")).toBeTruthy();
    expect(within(dialog).getByText("输出")).toBeTruthy();
    expect(within(dialog).getByText("75,096 tok")).toBeTruthy();
  });

  it("opens the context usage popover with system/tools/messages breakdown", () => {
    useSessionStatsStore.setState({
      sessionId: "s1",
      loaded: true,
      enabled: true,
      error: null,
      stats: {
        ...EMPTY_SESSION_STATS,
        turns: 1,
        steps: 3,
        contextPct: 20,
        contextEst: 24_000,
        contextUsable: 120_000,
        contextWindow: 1_048_576,
        contextSystem: 5_800,
        contextTools: 9_400,
        contextMessages: 8_800,
      },
    });
    render(<SessionStatsStrip />);
    expect(screen.getByText("20%")).toBeTruthy();

    fireEvent.click(screen.getByTitle("上下文已用"));
    const dialog = screen.getByRole("dialog", { name: "上下文已用" });
    expect(within(dialog).getByText(/上下文已用/)).toBeTruthy();
    expect(within(dialog).getByText("~24K / 120K")).toBeTruthy();
    expect(within(dialog).getByText("系统提示词")).toBeTruthy();
    expect(within(dialog).getByText("~5.8K")).toBeTruthy();
    expect(within(dialog).getByText("工具定义")).toBeTruthy();
    expect(within(dialog).getByText("~9.4K")).toBeTruthy();
    expect(within(dialog).getByText("对话消息")).toBeTruthy();
    expect(within(dialog).getByText("~8.8K")).toBeTruthy();
    expect(document.querySelectorAll(".session-usage-segment")).toHaveLength(3);
  });

  it("switches between popovers without stacking them", () => {
    useSessionStatsStore.setState({
      sessionId: "s1",
      loaded: true,
      enabled: true,
      error: null,
      stats: {
        ...EMPTY_SESSION_STATS,
        turns: 1,
        steps: 3,
        promptTokens: 1000,
        completionTokens: 100,
        contextPct: 10,
      },
    });
    render(<SessionStatsStrip />);

    fireEvent.click(screen.getByTitle("Token 用量"));
    expect(screen.getByRole("dialog", { name: "Token 用量" })).toBeTruthy();
    fireEvent.click(screen.getByTitle("上下文已用"));
    expect(screen.queryByRole("dialog", { name: "Token 用量" })).toBeNull();
    expect(screen.getByRole("dialog", { name: "上下文已用" })).toBeTruthy();
    fireEvent.keyDown(document, { key: "Escape" });
    expect(screen.queryByRole("dialog")).toBeNull();
  });
});
