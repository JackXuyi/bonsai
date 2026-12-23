"use client";

// Composer 底部会话统计条（plan-session-stats v1 P0）。
import { useEffect, useId, useRef, useState } from "react";
import {
  contextPctValue,
  formatAvgTtft,
  formatCacheHit,
  formatContextPct,
  formatDurationMs,
  formatOutputSpeed,
  formatRoundsSteps,
  formatTotalTokens,
  shouldShowSessionStats,
  tokenUsageDetail,
} from "@/lib/sessionStats";
import { useSessionStatsStore } from "@/lib/stores/useSessionStatsStore";
import { ContextUsagePopover } from "./ContextUsagePopover";
import {
  SessionStatsClockGlyph,
  SessionStatsRingGlyph,
  SessionStatsTokenGlyph,
} from "./SessionStatsGlyphs";
import { TokenUsagePopover } from "./TokenUsagePopover";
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

type OpenPanel = "overview" | "tokens" | "context" | null;

export function SessionStatsStrip({ className }: SessionStatsStripProps) {
  const stats = useSessionStatsStore((s) => s.stats);
  const enabled = useSessionStatsStore((s) => s.enabled);
  const error = useSessionStatsStore((s) => s.error);
  const [open, setOpen] = useState<OpenPanel>(null);
  const rootRef = useRef<HTMLDivElement>(null);
  const popoverId = useId();

  useEffect(() => {
    if (!open) return;
    function onDoc(e: MouseEvent) {
      if (!rootRef.current?.contains(e.target as Node)) setOpen(null);
    }
    function onKey(e: KeyboardEvent) {
      if (e.key === "Escape") setOpen(null);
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
  const pct = contextPctValue(stats);
  const tokenDetail = tokenUsageDetail(stats);
  const tokenPill =
    totalTok || cache
      ? [totalTok, cache].filter(Boolean).join(" · ")
      : null;

  function toggle(panel: Exclude<OpenPanel, null>) {
    setOpen((v) => (v === panel ? null : panel));
  }

  return (
    <div ref={rootRef} className={stripClass}>
      <button
        type="button"
        className={sessionStatsPillBtn}
        aria-expanded={open === "overview"}
        aria-haspopup="dialog"
        aria-controls={open === "overview" ? popoverId : undefined}
        aria-label={`会话统计：${rounds}`}
        title="会话统计"
        onClick={() => toggle("overview")}
      >
        <span className={sessionStatsIco} aria-hidden="true">
          <SessionStatsClockGlyph />
        </span>
        <span>{rounds}</span>
      </button>

      {tokenDetail ? (
        <button
          type="button"
          className={sessionStatsPillBtn}
          aria-expanded={open === "tokens"}
          aria-haspopup="dialog"
          aria-controls={open === "tokens" ? popoverId : undefined}
          aria-label={`Token 用量：${tokenPill ?? ""}`}
          title="Token 用量"
          onClick={() => toggle("tokens")}
        >
          <span className={sessionStatsIco} aria-hidden="true">
            <SessionStatsTokenGlyph />
          </span>
          <span>{tokenPill}</span>
        </button>
      ) : tokenPill ? (
        <span className={sessionStatsPill} title="Token / 缓存">
          <span className={sessionStatsIco} aria-hidden="true">
            <SessionStatsTokenGlyph />
          </span>
          <span>{tokenPill}</span>
        </span>
      ) : null}

      {ctx && pct != null ? (
        <button
          type="button"
          className={sessionStatsPillBtn}
          aria-expanded={open === "context"}
          aria-haspopup="dialog"
          aria-controls={open === "context" ? popoverId : undefined}
          aria-label={`上下文已用 ${ctx}`}
          title="上下文已用"
          onClick={() => toggle("context")}
        >
          <span className={sessionStatsRing} aria-hidden="true">
            <SessionStatsRingGlyph pct={pct} />
          </span>
          <span>{ctx}</span>
        </button>
      ) : null}

      {open === "overview" ? (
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

      {open === "tokens" && tokenDetail ? (
        <TokenUsagePopover id={popoverId} detail={tokenDetail} />
      ) : null}

      {open === "context" && ctx ? (
        <ContextUsagePopover id={popoverId} stats={stats} />
      ) : null}
    </div>
  );
}
