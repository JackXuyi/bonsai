"use client";

// 链路追踪视图（spec-s8 S8-d + plan-llm-call-trace P1）：
// 数据获取 + 回合摘要卡（含 token/TTFT pills）+ 时间线。
import { useEffect, useState } from "react";
import { turnTraceFindByEvent, turnTraceGet } from "@/lib/commands";
import { formatWhen } from "@/lib/format";
import type { TurnTrace } from "@/lib/types";
import { TraceTimeline } from "./TraceTimeline";
import { cn } from "@/lib/cn";
import { hintLine } from "@/lib/uiText";
import {
  traceBadge,
  traceBadges,
  traceEmpty,
  traceHintLine,
  traceLine,
  traceObs,
  traceObsPill,
  traceSummary,
  traceView,
} from "./traceClasses";

const KIND_LABEL: Record<TurnTrace["kind"], string> = {
  model: "模型回合",
  tool: "工具回合",
  crisis: "危机拦截",
  proactive: "主动搭话",
};

type LoadState = "loading" | "missing" | "error" | "ready";

function formatTok(n: number): string {
  if (n >= 10_000) return `${(n / 1000).toFixed(1).replace(/\.0$/, "")}k`;
  if (n >= 1000) return `${(n / 1000).toFixed(1)}k`;
  return String(n);
}

function cacheHitRate(trace: TurnTrace): number | null {
  const read = trace.cacheReadTokens;
  const write = trace.cacheWriteTokens ?? 0;
  const prompt = trace.promptTokensActual;
  if (read == null || prompt == null) return null;
  const uncached = Math.max(0, prompt - read);
  const denom = uncached + read + write;
  if (denom <= 0) return null;
  return read / denom;
}

function avgTtftLabel(trace: TurnTrace): string | null {
  const ms = trace.ttftMs;
  const steps = trace.ttftSteps;
  if (ms == null || ms < 0) return null;
  const n = steps != null && steps > 0 ? steps : 1;
  const avg = Math.round(ms / n);
  return avg >= 1000 ? `首 token 均 ${(avg / 1000).toFixed(1)}s` : `首 token 均 ${avg}ms`;
}

function tpsLabel(trace: TurnTrace): string | null {
  const dec = trace.decodeMs;
  const tok = trace.decodeTokens;
  if (dec == null || tok == null || dec < 200 || tok <= 0) return null;
  const tps = (tok / dec) * 1000;
  return `${tps >= 10 ? Math.round(tps) : tps.toFixed(1)} tok/s`;
}

export function TraceView({ turnId, eventId }: { turnId?: number; eventId?: number }) {
  const [trace, setTrace] = useState<TurnTrace | null>(null);
  const [state, setState] = useState<LoadState>("loading");

  useEffect(() => {
    let cancelled = false;
    setState("loading");
    void (async () => {
      try {
        let id = turnId;
        if (!id && eventId) id = (await turnTraceFindByEvent(eventId)) ?? undefined;
        const t = id ? await turnTraceGet(id) : null;
        if (cancelled) return;
        if (t) {
          setTrace(t);
          setState("ready");
        } else {
          setState("missing");
        }
      } catch {
        if (!cancelled) setState("error");
      }
    })();
    return () => {
      cancelled = true;
    };
  }, [turnId, eventId]);

  if (state === "loading") {
    return <p className={cn(hintLine, traceEmpty)}>链路读取中…</p>;
  }
  if (state === "missing" || state === "error") {
    return (
      <div className={traceEmpty}>
        <p className="empty-title">{state === "error" ? "链路读取失败" : "没有留下记录"}</p>
        <p className="empty-sub">
          {state === "error"
            ? "本地数据库读取出错了，稍后再试。"
            : "这条消息产生于链路追踪上线之前，没有留下记录。"}
        </p>
      </div>
    );
  }
  if (!trace) return null;

  const hit = cacheHitRate(trace);
  const ttft = avgTtftLabel(trace);
  const tps = tpsLabel(trace);
  const inTok = trace.promptTokensActual ?? null;
  const outTok = trace.completionTokens ?? null;
  const estOnly =
    inTok == null && trace.promptTokensEst != null ? trace.promptTokensEst : null;

  return (
    <div className={traceView}>
      <div className={traceSummary}>
        <div className={traceBadges}>
          <span className={traceBadge("kind")}>{KIND_LABEL[trace.kind]}</span>
          {trace.toolLabel && (
            <span className={traceBadge()}>{trace.toolLabel}</span>
          )}
          {trace.durationMs != null && (
            <span className={traceBadge()}>
              总耗时 {Math.max(1, Math.round(trace.durationMs))}ms
            </span>
          )}
          {trace.filterReport && <FilterBadge report={trace.filterReport} />}
          {trace.errorKind && (
            <span className={traceBadge("bad")}>
              失败 {trace.errorKind}
              {trace.attempts != null ? ` ×${trace.attempts}` : ""}
            </span>
          )}
        </div>
        {(inTok != null ||
          outTok != null ||
          estOnly != null ||
          hit != null ||
          ttft ||
          tps ||
          (trace.droppedTurns != null && trace.droppedTurns > 0)) && (
          <div className={traceObs} aria-label="本轮观测">
            {inTok != null && (
              <span className={traceObsPill}>入 {formatTok(inTok)}</span>
            )}
            {outTok != null && (
              <span className={traceObsPill}>出 {formatTok(outTok)}</span>
            )}
            {estOnly != null && (
              <span className={traceObsPill}>估 {formatTok(estOnly)} tok</span>
            )}
            {hit != null && (
              <span className={traceObsPill}>
                缓存命中 {Math.round(hit * 100)}%
              </span>
            )}
            {ttft && <span className={traceObsPill}>{ttft}</span>}
            {tps && <span className={traceObsPill}>{tps}</span>}
            {trace.droppedTurns != null && trace.droppedTurns > 0 && (
              <span className={traceObsPill}>丢 {trace.droppedTurns} 轮</span>
            )}
          </div>
        )}
        {trace.userText && (
          <p className={traceLine(true)}>用户：{trace.userText}</p>
        )}
        {trace.replyText && (
          <p className={traceLine()}>回复：{trace.replyText}</p>
        )}
        <p className={traceHintLine}>
          {formatWhen(trace.ts)} · {trace.steps.length} 步 · 会话 {trace.sessionId}
        </p>
      </div>
      <TraceTimeline steps={trace.steps} />
    </div>
  );
}

/** 过滤报告徽标：有顶嘴证据标黄，全过标绿。 */
function FilterBadge({ report }: { report: string }) {
  let explicit = false;
  let hedged = false;
  try {
    const parsed = JSON.parse(report) as { explicit?: boolean; hedged?: boolean };
    explicit = Boolean(parsed.explicit);
    hedged = Boolean(parsed.hedged);
  } catch {
    // 坏 JSON 就当没看见——摘要卡不是排障工具本身
  }
  if (explicit || hedged) {
    return <span className={traceBadge("warn")}>过滤：有顶嘴证据</span>;
  }
  return <span className={traceBadge("ok")}>过滤通过</span>;
}
