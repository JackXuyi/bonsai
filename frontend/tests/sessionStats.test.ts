import { describe, expect, it } from "vitest";
import {
  EMPTY_SESSION_STATS,
  contextBreakdown,
  contextMeterSegments,
  contextPctValue,
  formatAvgTtft,
  formatCacheHit,
  formatContextPct,
  formatDurationMs,
  formatExactTokens,
  formatOutputSpeed,
  formatRoundsSteps,
  formatTokenCount,
  formatTotalTokens,
  shouldShowSessionStats,
  tokenUsageDetail,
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
    expect(contextPctValue(stats({ contextPct: 120 }))).toBe(100);
    expect(contextPctValue(EMPTY_SESSION_STATS)).toBeNull();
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

  it("formats exact token totals and the token usage breakdown", () => {
    expect(formatExactTokens(19_949_577)).toBe("19,949,577");
    expect(formatTokenCount(19_949_577)).toBe("19.9M");

    const s = stats({
      promptTokens: 19_874_481,
      completionTokens: 75_096,
      cacheRead: 19_719_552,
      cacheHitRate: 0.9922,
    });
    const detail = tokenUsageDetail(s);
    expect(detail).not.toBeNull();
    expect(detail?.total).toBe(19_949_577);
    expect(detail?.cacheHitPct).toBe(99);
    expect(detail?.uncachedInput).toBe(154_929);
    expect(detail?.cacheRead).toBe(19_719_552);
    expect(detail?.output).toBe(75_096);
    expect(tokenUsageDetail(EMPTY_SESSION_STATS)).toBeNull();

    const noCache = tokenUsageDetail(stats({ promptTokens: 1000, completionTokens: 100 }));
    expect(noCache?.uncachedInput).toBe(1000);
    expect(noCache?.cacheRead).toBeNull();
    expect(noCache?.cacheHitPct).toBeNull();
  });

  it("derives context breakdown segments and meter widths", () => {
    const s = stats({
      contextPct: 20,
      contextEst: 1000,
      contextUsable: 5000,
      contextSystem: 200,
      contextTools: 100,
      contextMessages: 700,
    });
    expect(contextBreakdown(s)).toEqual({ system: 200, tools: 100, messages: 700 });
    expect(contextMeterSegments(s).map((x) => Math.round(x.pct))).toEqual([4, 2, 14]);
    expect(contextBreakdown(stats({ contextPct: 20 }))).toBeNull();
    expect(contextMeterSegments(stats({ contextPct: 20 }))).toEqual([]);
  });
});
