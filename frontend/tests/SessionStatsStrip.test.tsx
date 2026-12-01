import { cleanup, fireEvent, render, screen } from "@testing-library/react";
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
});
