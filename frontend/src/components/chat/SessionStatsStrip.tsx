"use client";

// Composer 底部会话统计条（plan-session-stats v1 P0）。
import { useEffect, useId, useRef, useState } from "react";
import {
  formatAvgTtft,
  formatCacheHit,
  formatContextPct,
  formatDurationMs,
  formatOutputSpeed,
  formatRoundsSteps,
  formatTotalTokens,
  shouldShowSessionStats,
} from "@/lib/sessionStats";
import { useSessionStatsStore } from "@/lib/stores/useSessionStatsStore";
import {
  sessionStatsIco,
  sessionStatsPill,
  sessionStatsPillBtn,
  sessionStatsPopover,
  sessionStatsPopoverHead,
  sessionStatsPopoverMeta,
  sessionStatsPopoverRows,
  sessionStatsPopoverTitle,
  sessionStatsRing,
  sessionStatsStrip,
} from "./composerClasses";

export type SessionStatsStripProps = {
  /** 可选：外部控制；默认读 store */
  className?: string;
};

export function SessionStatsStrip({ className }: SessionStatsStripProps) {
  const stats = useSessionStatsStore((s) => s.stats);
  const enabled = useSessionStatsStore((s) => s.enabled);
  const error = useSessionStatsStore((s) => s.error);
  const [open, setOpen] = useState(false);
  const rootRef = useRef<HTMLDivElement>(null);
  const popoverId = useId();

  useEffect(() => {
    if (!open) return;
    function onDoc(e: MouseEvent) {
      if (!rootRef.current?.contains(e.target as Node)) setOpen(false);
    }
    function onKey(e: KeyboardEvent) {
      if (e.key === "Escape") setOpen(false);
    }
    document.addEventListener("mousedown", onDoc);
    document.addEventListener("keydown", onKey);
    return () => {
      document.removeEventListener("mousedown", onDoc);
      document.removeEventListener("keydown", onKey);
    };
  }, [open]);

  if (!enabled) return null;

  const stripClass = sessionStatsStrip(className);
  if (!shouldShowSessionStats(stats)) {
    if (!error) return null;
    return (
      <div className={stripClass}>
        <span className={sessionStatsPill} role="status">
          统计暂时读不到
        </span>
      </div>
    );
  }

  const rounds = formatRoundsSteps(stats);
  const totalTok = formatTotalTokens(stats);
  const cache = formatCacheHit(stats);
  const ctx = formatContextPct(stats);
  const tokenPill =
    totalTok || cache
      ? [totalTok, cache].filter(Boolean).join(" · ")
      : null;

  return (
    <div ref={rootRef} className={stripClass}>
      <button
        type="button"
        className={sessionStatsPillBtn}
        aria-expanded={open}
        aria-controls={popoverId}
        title="会话统计"
        onClick={() => setOpen((v) => !v)}
      >
        <span className={sessionStatsIco} aria-hidden="true">
          <svg viewBox="0 0 16 16" width="14" height="14">
            <circle cx="8" cy="8" r="6.25" fill="none" stroke="currentColor" strokeWidth="1.25" />
            <path
              d="M8 4.5v4l2.5 1.5"
              fill="none"
              stroke="currentColor"
              strokeWidth="1.25"
              strokeLinecap="round"
            />
          </svg>
        </span>
        <span>{rounds}</span>
      </button>

      {tokenPill ? (
        <span className={sessionStatsPill} title="Token / 缓存">
          <span className={sessionStatsIco} aria-hidden="true">
            <svg viewBox="0 0 16 16" width="14" height="14">
              <rect
                x="3"
                y="2.5"
                width="10"
                height="11"
                rx="1.5"
                fill="none"
                stroke="currentColor"
                strokeWidth="1.25"
              />
              <path d="M5.5 5.5h5M5.5 8h5M5.5 10.5h3" stroke="currentColor" strokeWidth="1.25" strokeLinecap="round" />
            </svg>
          </span>
          <span>{tokenPill}</span>
        </span>
      ) : null}

      {ctx ? (
        <span className={sessionStatsPill} title="上下文占用">
          <span className={sessionStatsRing} aria-hidden="true">
            <svg viewBox="0 0 16 16" width="14" height="14">
              <circle
                cx="8"
                cy="8"
                r="5.5"
                fill="none"
                stroke="currentColor"
                strokeOpacity="0.25"
                strokeWidth="1.5"
              />
              <circle
                className="session-stats-ring-arc"
                cx="8"
                cy="8"
                r="5.5"
                fill="none"
                stroke="currentColor"
                strokeWidth="1.5"
                strokeLinecap="round"
                pathLength={100}
                strokeDasharray={`${Math.round(Math.max(0, Math.min(100, stats.contextPct ?? 0)))} 100`}
                transform="rotate(-90 8 8)"
              />
            </svg>
          </span>
          <span>{ctx}</span>
        </span>
      ) : null}

      {open ? (
        <div
          id={popoverId}
          className={sessionStatsPopover}
          role="dialog"
          aria-label="会话统计"
        >
          <div className={sessionStatsPopoverHead}>
            <span className={sessionStatsPopoverTitle}>会话统计</span>
            <span className={sessionStatsPopoverMeta}>
              {stats.turns} 轮 {stats.steps} 步
            </span>
          </div>
          <dl className={sessionStatsPopoverRows}>
            <div>
              <dt>模型用时</dt>
              <dd>{formatDurationMs(stats.llmMs)}</dd>
            </div>
            <div>
              <dt>工具调用用时</dt>
              <dd>{formatDurationMs(stats.toolMs)}</dd>
            </div>
            <div>
              <dt>首 token 平均</dt>
              <dd>{formatAvgTtft(stats)}</dd>
            </div>
            <div>
              <dt>输出速度</dt>
              <dd>{formatOutputSpeed(stats)}</dd>
            </div>
          </dl>
        </div>
      ) : null}
    </div>
  );
}
