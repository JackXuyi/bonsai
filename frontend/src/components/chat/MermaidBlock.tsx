"use client";

import { memo, useEffect, useState } from "react";
import { DiagramFrame } from "./DiagramFrame";
import { renderMermaid } from "@/lib/mermaidRender";

export type MermaidBlockProps = {
  source: string;
  /** 流式或围栏未闭合：只显示源码，不出图 */
  pending?: boolean;
};

/** 同源码复用，避免 ReactMarkdown 每 token 重挂载时闪回「渲染中」。 */
const svgCache = new Map<string, string>();
const CACHE_CAP = 32;

function cacheSet(source: string, svg: string) {
  svgCache.set(source, svg);
  if (svgCache.size > CACHE_CAP) {
    const first = svgCache.keys().next().value;
    if (first !== undefined) svgCache.delete(first);
  }
}

function MermaidBlockInner({ source, pending }: MermaidBlockProps) {
  const [svg, setSvg] = useState<string | null>(() => svgCache.get(source) ?? null);
  const [error, setError] = useState<string | null>(null);

  useEffect(() => {
    if (pending) {
      setError(null);
      return;
    }
    const cached = svgCache.get(source);
    if (cached) {
      setSvg(cached);
      setError(null);
      return;
    }
    let cancelled = false;
    const timer = window.setTimeout(() => {
      void renderMermaid(source)
        .then((out) => {
          if (cancelled) return;
          cacheSet(source, out);
          setSvg(out);
          setError(null);
        })
        .catch((e: unknown) => {
          if (cancelled) return;
          const msg = e instanceof Error ? e.message : String(e);
          console.warn("[mermaid]", msg);
          setError(msg || "parse");
        });
    }, 300);
    return () => {
      cancelled = true;
      window.clearTimeout(timer);
    };
  }, [source, pending]);

  // 流式 pending：固定用源码视图，避免半图半码高度来回跳
  const showError = error && !pending ? error : null;

  return (
    <DiagramFrame
      title="mermaid"
      source={source}
      error={showError}
      pending={pending}
      className="min-h-[120px]"
    >
      {svg && !pending ? (
        <div
          className="overflow-x-auto [&_svg]:mx-auto [&_svg]:max-w-full [&_svg]:h-auto"
          data-testid="mermaid-svg"
          dangerouslySetInnerHTML={{ __html: svg }}
        />
      ) : (
        <p className="m-0 text-[11.5px] text-muted">
          {pending ? "图表生成中…" : "渲染中…"}
        </p>
      )}
    </DiagramFrame>
  );
}

export const MermaidBlock = memo(MermaidBlockInner);
