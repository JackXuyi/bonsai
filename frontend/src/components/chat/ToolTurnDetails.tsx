"use client";

// 气泡内工具回合展开（plan-mcp-parity M2）：拉 turn_trace 的 tool_call 步。
import { useEffect, useState } from "react";
import { ToolArgsView } from "@/components/agent/ToolArgsView";
import { remoteBadge } from "@/components/agent/agentChrome";
import { Button } from "@/components/ui/Button";
import { mcpToolImageDataUrl, turnTraceGet } from "@/lib/commands";
import type { TraceStep, TurnTrace } from "@/lib/types";
import { hintLine } from "@/lib/uiText";
import { ToolResultBlock } from "@/components/trace/TraceTimeline";

const IMAGES_MARK = /\[\[mcp_images:([\s\S]*?)\]\]\s*$/;

function parseImages(
  summary: string | null | undefined,
): { text: string; images: { mime: string; relPath: string; remote?: boolean }[] } {
  if (!summary) return { text: "", images: [] };
  const m = summary.match(IMAGES_MARK);
  if (!m) return { text: summary, images: [] };
  const text = summary.slice(0, m.index).trimEnd();
  try {
    const raw = JSON.parse(m[1]) as { mime?: string; relPath?: string; remote?: boolean }[];
    const images = Array.isArray(raw)
      ? raw.filter((x) => x && typeof x.relPath === "string" && typeof x.mime === "string")
      : [];
    return {
      text,
      images: images.map((x) => ({
        mime: x.mime!,
        relPath: x.relPath!,
        remote: !!x.remote,
      })),
    };
  } catch {
    return { text: summary, images: [] };
  }
}

function ToolCallStep({ step }: { step: TraceStep }) {
  const parsed = parseImages(step.summary);
  const imageKey = parsed.images.map((i) => i.relPath).join("|");
  const [srcs, setSrcs] = useState<Record<string, string>>({});

  useEffect(() => {
    let cancelled = false;
    const images = parseImages(step.summary).images;
    void (async () => {
      const next: Record<string, string> = {};
      for (const img of images) {
        try {
          next[img.relPath] = await mcpToolImageDataUrl(img.relPath);
        } catch {
          /* skip broken */
        }
      }
      if (!cancelled) setSrcs(next);
    })();
    return () => {
      cancelled = true;
    };
  }, [step.summary, imageKey]);

  return (
    <div className="mt-1 rounded-[6px] border border-solid border-line bg-bg-sunk px-2 py-1.5">
      <div className="mb-1 flex flex-wrap items-center gap-1.5 text-xs">
        <span className="font-semibold text-ink">{step.title}</span>
        {step.outcome ? <span className="text-muted">{step.outcome}</span> : null}
        {parsed.images.some((i) => i.remote) ? (
          <span className={remoteBadge}>remote</span>
        ) : null}
      </div>
      {step.argsJson ? <ToolArgsView raw={step.argsJson} /> : null}
      {parsed.text ? <ToolResultBlock text={parsed.text} /> : null}
      {parsed.images.length > 0 ? (
        <div className="mt-1.5 flex flex-wrap gap-2">
          {parsed.images.map((img) =>
            srcs[img.relPath] ? (
              // eslint-disable-next-line @next/next/no-img-element -- 本机 MCP 附件 data URL
              <img
                key={img.relPath}
                src={srcs[img.relPath]}
                alt="MCP 工具返回图片"
                className="max-h-40 max-w-full rounded-[4px] border border-solid border-line"
              />
            ) : (
              <span key={img.relPath} className={hintLine}>
                图片加载中…
              </span>
            ),
          )}
        </div>
      ) : null}
    </div>
  );
}

export function ToolTurnDetails({
  turnId,
  note,
}: {
  turnId?: number | null;
  note?: string;
}) {
  const looksTool = !!note && (note.includes("🔧") || note.includes("经 "));
  const [open, setOpen] = useState(false);
  const [trace, setTrace] = useState<TurnTrace | null>(null);
  const [error, setError] = useState<string | null>(null);

  useEffect(() => {
    if (!open || !turnId) return;
    let cancelled = false;
    void turnTraceGet(turnId)
      .then((t) => {
        if (!cancelled) {
          setTrace(t);
          setError(null);
        }
      })
      .catch((e) => {
        if (!cancelled) setError(String(e));
      });
    return () => {
      cancelled = true;
    };
  }, [open, turnId]);

  if (!turnId || !looksTool) return null;

  const steps = (trace?.steps ?? []).filter((s) => s.stepKind === "tool_call");

  return (
    <div className="tool-turn-details mt-1" data-testid="tool-turn-details">
      <Button
        variant="ghost"
        size="xs"
        aria-expanded={open}
        onClick={() => setOpen((v) => !v)}
      >
        {open ? "收起工具详情" : "展开工具详情"}
      </Button>
      {open ? (
        <div className="mt-1">
          {error ? <p className={hintLine}>{error}</p> : null}
          {!trace && !error ? <p className={hintLine}>加载中…</p> : null}
          {trace && steps.length === 0 ? (
            <p className={hintLine}>本回合没有工具调用记录。</p>
          ) : null}
          {steps.map((s) => (
            <ToolCallStep key={`${s.seq}-${s.title}`} step={s} />
          ))}
        </div>
      ) : null}
    </div>
  );
}
