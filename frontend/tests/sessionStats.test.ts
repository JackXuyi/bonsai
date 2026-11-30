import { describe, expect, it } from "vitest";
import {
  EMPTY_SESSION_STATS,
  formatAvgTtft,
  formatCacheHit,
  formatContextPct,
  formatDurationMs,
  formatOutputSpeed,
  formatRoundsSteps,
  formatTokenCount,
  formatTotalTokens,
  shouldShowSessionStats,
} from "@/lib/sessionStats";
import type { SessionStats } from "@/lib/types";

function stats(partial: Partial<SessionStats>): SessionStats {
  return { ...EMPTY_SESSION_STATS, ...partial };
}

describe("sessionStats formatters", () => {
  it("hides strip when turns is 0", () => {
    expect(shouldShowSessionStats(EMPTY_SESSION_STATS)).toBe(false);
    expect(shouldShowSessionStats(stats({ turns: 1, steps: 2 }))).toBe(true);
  });

  it("formats rounds / steps and optional tps", () => {
    expect(formatRoundsSteps(stats({ turns: 1, steps: 24 }))).toBe("1 轮 24 步");
    expect(formatRoundsSteps(stats({ turns: 1, steps: 24, tps: 38 }))).toBe(
      "1 轮 24 步 · 38 tok/s"
    );
  });

  it("formats duration walls", () => {
    expect(formatDurationMs(null)).toBe("—");
    expect(formatDurationMs(20 * 60_000 + 8_000)).toBe("20 分 8 秒");
    expect(formatDurationMs(1100)).toBe("1.1 秒");
    expect(formatDurationMs(500)).toBe("500 毫秒");
  });

  it("avg ttft and output speed degrade honestly", () => {
    expect(formatAvgTtft(EMPTY_SESSION_STATS)).toBe("—");
    expect(formatAvgTtft(stats({ ttftMs: 2200, ttftSteps: 2 }))).toBe("1.1 秒");
    expect(formatOutputSpeed(EMPTY_SESSION_STATS)).toBe("—");
    expect(formatOutputSpeed(stats({ tps: 38.2 }))).toBe("38 tok/s");
  });

  it("hides token / cache pills without usage", () => {
    expect(formatTotalTokens(EMPTY_SESSION_STATS)).toBeNull();
    expect(formatCacheHit(EMPTY_SESSION_STATS)).toBeNull();
    expect(formatTotalTokens(stats({ promptTokens: 1500, completionTokens: 500 }))).toBe(
      "2K tok"
    );
    expect(formatCacheHit(stats({ cacheHitRate: 0.95 }))).toBe("缓存命中 95%");
    expect(formatTokenCount(2_000_000)).toBe("2M");
  });

  it("formats context percent", () => {
    expect(formatContextPct(EMPTY_SESSION_STATS)).toBeNull();
    expect(formatContextPct(stats({ contextPct: 13.4 }))).toBe("13%");
  });

  it("shows token and cache pills together when usage exists", () => {
    const s = stats({
      turns: 1,
      steps: 2,
      promptTokens: 1_900_000,
      completionTokens: 100_000,
      cacheHitRate: 0.95,
      tps: 38,
    });
    expect(formatRoundsSteps(s)).toContain("38 tok/s");
    expect(formatTotalTokens(s)).toBe("2M tok");
    expect(formatCacheHit(s)).toBe("缓存命中 95%");
  });
});
