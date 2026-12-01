"use client";

// 会话统计条状态（plan-session-stats v1）：权威合计来自 session_stats_get。
import { create } from "zustand";
import { sessionStatsGet, sessionStatsUiGet } from "@/lib/commands";
import { EMPTY_SESSION_STATS } from "@/lib/sessionStats";
import { inTauri } from "@/lib/tauriInvoke";
import type { SessionStats } from "@/lib/types";

interface SessionStatsState {
  sessionId: string | null;
  stats: SessionStats;
  loaded: boolean;
  /** settings `ui:session_stats`；缺省开 */
  enabled: boolean;
  /** 最近一次 hydrate 失败原因；成功后清空。UI 只用固定文案。 */
  error: string | null;
  /** 拉快照；切会话或 turn_done 后调用 */
  hydrate: (sessionId: string) => Promise<void>;
  /** Channel `stats_tick` 提示合并（权威仍以 hydrate 为准） */
  applyTick: (sessionId: string, tick: SessionStats) => void;
  loadEnabled: () => Promise<void>;
  setEnabled: (enabled: boolean) => void;
  clear: () => void;
}

export const useSessionStatsStore = create<SessionStatsState>((set, get) => ({
  sessionId: null,
  stats: EMPTY_SESSION_STATS,
  loaded: false,
  enabled: true,
  error: null,

  clear: () =>
    set({
      sessionId: null,
      stats: EMPTY_SESSION_STATS,
      loaded: false,
      error: null,
    }),

  setEnabled: (enabled) => set({ enabled }),

  loadEnabled: async () => {
    if (!inTauri) return;
    try {
      const on = await sessionStatsUiGet();
      if (typeof on === "boolean") set({ enabled: on });
    } catch (e) {
      const message = e instanceof Error ? e.message : String(e);
      console.warn("[session-stats] pref read failed", message);
    }
  },

  applyTick: (sessionId, tick) => {
    const id = sessionId.trim();
    if (!id || get().sessionId !== id) return;
    set({ stats: { ...EMPTY_SESSION_STATS, ...tick }, loaded: true, error: null });
  },

  hydrate: async (sessionId: string) => {
    const id = sessionId.trim();
    if (!id) {
      get().clear();
      return;
    }
    const switching = get().sessionId !== id;
    set({
      sessionId: id,
      error: null,
      ...(switching ? { stats: EMPTY_SESSION_STATS, loaded: false } : {}),
    });
    if (!inTauri) {
      set({ stats: EMPTY_SESSION_STATS, loaded: true, error: null });
      return;
    }
    try {
      const stats = await sessionStatsGet(id);
      if (get().sessionId !== id) return;
      set({ stats, loaded: true, error: null });
    } catch (e) {
      if (get().sessionId !== id) return;
      const message = e instanceof Error ? e.message : String(e);
      console.warn("[session-stats] hydrate failed", message);
      // 同会话刷新失败保留上次数字；刚切过来则仍是空快照，由条上的固定文案说明。
      set({ error: message, loaded: true });
    }
  },
}));
