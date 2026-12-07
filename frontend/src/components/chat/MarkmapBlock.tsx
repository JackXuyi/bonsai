"use client";

import { useEffect, useRef, useState } from "react";
import { DiagramFrame } from "./DiagramFrame";
import { mountMarkmap, transformMarkmap } from "@/lib/markmapRender";

export type MarkmapBlockProps = {
  source: string;
  pending?: boolean;
};

export function MarkmapBlock({ source, pending }: MarkmapBlockProps) {
  const svgRef = useRef<SVGSVGElement | null>(null);
  const mmRef = useRef<{ fit: () => void; destroy?: () => void } | null>(null);
  const [error, setError] = useState<string | null>(null);
  const [ready, setReady] = useState(false);

  useEffect(() => {
    if (pending) {
      setReady(false);
      setError(null);
      return;
    }
    let cancelled = false;
    const timer = window.setTimeout(() => {
      void (async () => {
        try {
          const root = await transformMarkmap(source);
          if (cancelled || !svgRef.current) return;
          mmRef.current?.destroy?.();
          // 清空旧节点
          while (svgRef.current.firstChild) {
            svgRef.current.removeChild(svgRef.current.firstChild);
          }
          mmRef.current = await mountMarkmap(svgRef.current, root, {
            zoom: false,
          });
          setError(null);
          setReady(true);
        } catch (e: unknown) {
          if (cancelled) return;
          const msg = e instanceof Error ? e.message : String(e);
          console.warn("[markmap]", msg);
          setError(msg || "parse");
          setReady(false);
        }
      })();
    }, 300);
    return () => {
      cancelled = true;
      window.clearTimeout(timer);
      mmRef.current?.destroy?.();
      mmRef.current = null;
    };
  }, [source, pending]);

  return (
    <DiagramFrame
      title="markmap"
      source={source}
      error={error}
      pending={pending}
      extraActions={
        ready ? (
          <button
            type="button"
            className="m-0 cursor-pointer rounded-[6px] border border-solid border-line bg-transparent px-1.5 py-0.5 font-[inherit] text-[10.5px] text-muted hover:border-accent hover:text-accent-ink"
            onClick={() => mmRef.current?.fit()}
          >
            适应宽度
          </button>
        ) : null
      }
    >
      <div
        className="h-[320px] w-full overflow-hidden"
        data-testid="markmap-host"
        onWheel={(e) => {
          // 气泡内禁用滚轮缩放，避免抢走消息流滚动
          e.stopPropagation();
        }}
      >
        <svg ref={svgRef} className="h-full w-full" role="img" aria-label="思维导图" />
        {!ready && !error ? (
          <p className="m-0 text-[11.5px] text-muted">
            {pending ? "导图生成中…" : "渲染中…"}
          </p>
        ) : null}
      </div>
    </DiagramFrame>
  );
}
