"use client";

// 会话统计条状态（plan-session-stats v1）：权威合计来自 session_stats_get。
import { create } from "zustand";
import { sessionStatsGet } from "@/lib/commands";
import { EMPTY_SESSION_STATS } from "@/lib/sessionStats";
import { inTauri } from "@/lib/tauriInvoke";
import type { SessionStats } from "@/lib/types";

interface SessionStatsState {
  sessionId: string | null;
  stats: SessionStats;
  loaded: boolean;
  /** 拉快照；切会话或 turn_done 后调用 */
  hydrate: (sessionId: string) => Promise<void>;
  /** Channel `stats_tick` 提示合并（权威仍以 hydrate 为准） */
  applyTick: (sessionId: string, tick: SessionStats) => void;
  clear: () => void;
}

export const useSessionStatsStore = create<SessionStatsState>((set, get) => ({
  sessionId: null,
  stats: EMPTY_SESSION_STATS,
  loaded: false,

  clear: () =>
    set({
      sessionId: null,
      stats: EMPTY_SESSION_STATS,
      loaded: false,
    }),

  applyTick: (sessionId, tick) => {
    const id = sessionId.trim();
    if (!id || get().sessionId !== id) return;
    set({ stats: { ...EMPTY_SESSION_STATS, ...tick }, loaded: true });
  },

  hydrate: async (sessionId: string) => {
    const id = sessionId.trim();
    if (!id) {
      get().clear();
      return;
    }
    set({ sessionId: id });
    if (!inTauri) {
      set({ stats: EMPTY_SESSION_STATS, loaded: true });
      return;
    }
    try {
      const stats = await sessionStatsGet(id);
      if (get().sessionId !== id) return;
      set({ stats, loaded: true });
    } catch {
      if (get().sessionId !== id) return;
      set({ stats: EMPTY_SESSION_STATS, loaded: true });
    }
  },
}));
