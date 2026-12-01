"use client";

// Composer 底部会话统计条开关（settings `ui:session_stats`，缺省开）。
import { useCallback, useEffect, useState } from "react";
import { sessionStatsUiGet, sessionStatsUiSet } from "@/lib/commands";
import { useSessionStatsStore } from "@/lib/stores/useSessionStatsStore";
import { toast } from "@/lib/stores/uiStore";
import { inTauri } from "@/lib/tauriInvoke";

export function SessionStatsCard() {
  const enabled = useSessionStatsStore((s) => s.enabled);
  const setEnabled = useSessionStatsStore((s) => s.setEnabled);
  const [loading, setLoading] = useState(true);

  const refresh = useCallback(async () => {
    if (!inTauri) {
      setLoading(false);
      return;
    }
    try {
      setEnabled(await sessionStatsUiGet());
    } catch {
      toast("会话统计开关读不到");
    } finally {
      setLoading(false);
    }
  }, [setEnabled]);

  useEffect(() => {
    void refresh();
  }, [refresh]);

  async function flip(next: boolean) {
    const prev = enabled;
    setEnabled(next);
    if (!inTauri) return;
    try {
      await sessionStatsUiSet(next);
    } catch {
      setEnabled(prev);
      toast("开关没存上");
    }
  }

  return (
    <section className="card" data-testid="session-stats-card">
      <div className="card-head">
        <div className="card-titles">
          <span className="card-title">会话统计</span>
          <span className="card-sub">输入框下方的轮次与用量</span>
        </div>
        <label className="tgl" title="在对话输入框下方显示统计条">
          <span className="master-label">{enabled ? "显示" : "隐藏"}</span>
          <input
            type="checkbox"
            checked={enabled}
            disabled={loading}
            onChange={(e) => void flip(e.target.checked)}
            data-testid="session-stats-toggle"
          />
          <span className="track">
            <span className="knob" />
          </span>
        </label>
      </div>
      <p className="hint-line">
        数字来自本机会话记录。关掉只藏这条，不停止记录。
      </p>
    </section>
  );
}
