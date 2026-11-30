// Session stats strip formatting（plan-session-stats v1）。纯函数，权威合计在 Rust。
import type { SessionStats } from "@/lib/types";

export const EMPTY_SESSION_STATS: SessionStats = {
  turns: 0,
  steps: 0,
  llmMs: 0,
  toolMs: 0,
  ttftMs: 0,
  ttftSteps: 0,
  decodeMs: 0,
  decodeTokens: 0,
  promptTokens: null,
  completionTokens: null,
  cacheRead: null,
  cacheWrite: null,
  cacheHitRate: null,
  contextPct: null,
  tps: null,
};

/** 有闭合步才显示整条 strip。 */
export function shouldShowSessionStats(stats: SessionStats | null | undefined): boolean {
  return !!stats && stats.turns > 0;
}

/** `1 轮 24 步`；可选附带 ` · 38 tok/s`。 */
export function formatRoundsSteps(stats: SessionStats): string {
  const base = `${stats.turns} 轮 ${stats.steps} 步`;
  if (stats.tps != null && Number.isFinite(stats.tps) && stats.tps > 0) {
    return `${base} · ${formatTps(stats.tps)}`;
  }
  return base;
}

export function formatTps(tps: number): string {
  if (tps >= 100) return `${Math.round(tps)} tok/s`;
  if (tps >= 10) return `${tps.toFixed(0)} tok/s`;
  return `${tps.toFixed(1)} tok/s`;
}

/** 总 token 文案；无 usage 返回 null（隐藏段）。 */
export function formatTotalTokens(stats: SessionStats): string | null {
  const prompt = stats.promptTokens ?? 0;
  const completion = stats.completionTokens ?? 0;
  const total = prompt + completion;
  if (total <= 0 && stats.promptTokens == null && stats.completionTokens == null) {
    return null;
  }
  if (total <= 0) return null;
  return `${formatTokenCount(total)} tok`;
}

export function formatTokenCount(n: number): string {
  if (n >= 1_000_000) {
    const m = n / 1_000_000;
    return m >= 10 ? `${Math.round(m)}M` : `${m.toFixed(1).replace(/\.0$/, "")}M`;
  }
  if (n >= 10_000) return `${Math.round(n / 1000)}K`;
  if (n >= 1000) return `${(n / 1000).toFixed(1).replace(/\.0$/, "")}K`;
  return String(Math.round(n));
}

/** `缓存命中 95%`；无 rate 返回 null。 */
export function formatCacheHit(stats: SessionStats): string | null {
  if (stats.cacheHitRate == null || !Number.isFinite(stats.cacheHitRate)) return null;
  const pct = Math.round(Math.max(0, Math.min(1, stats.cacheHitRate)) * 100);
  return `缓存命中 ${pct}%`;
}

export function formatContextPct(stats: SessionStats): string | null {
  if (stats.contextPct == null || !Number.isFinite(stats.contextPct)) return null;
  return `${Math.round(Math.max(0, Math.min(100, stats.contextPct)))}%`;
}

/** 墙钟 ms → `20 分 8 秒` / `1.1 秒` / `—`。 */
export function formatDurationMs(ms: number | null | undefined): string {
  if (ms == null || !Number.isFinite(ms) || ms < 0) return "—";
  if (ms < 1000) return `${Math.round(ms)} 毫秒`;
  const totalSec = ms / 1000;
  if (totalSec < 60) {
    const s = totalSec >= 10 ? Math.round(totalSec) : Number(totalSec.toFixed(1));
    return `${s} 秒`;
  }
  const mins = Math.floor(totalSec / 60);
  const secs = Math.round(totalSec % 60);
  if (mins >= 60) {
    const hrs = Math.floor(mins / 60);
    const remMin = mins % 60;
    return remMin > 0 ? `${hrs} 时 ${remMin} 分` : `${hrs} 时`;
  }
  return secs > 0 ? `${mins} 分 ${secs} 秒` : `${mins} 分`;
}

/** 平均 TTFT；无步 → —。 */
export function formatAvgTtft(stats: SessionStats): string {
  if (stats.ttftSteps <= 0 || stats.ttftMs <= 0) return "—";
  return formatDurationMs(stats.ttftMs / stats.ttftSteps);
}

export function formatOutputSpeed(stats: SessionStats): string {
  if (stats.tps == null || !Number.isFinite(stats.tps) || stats.tps <= 0) return "—";
  return formatTps(stats.tps);
}
