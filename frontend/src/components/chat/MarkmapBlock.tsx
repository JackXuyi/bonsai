"use client";

import { memo, useEffect, useRef, useState } from "react";
import { DiagramFrame } from "./DiagramFrame";
import { mountMarkmap, transformMarkmap } from "@/lib/markmapRender";

export type MarkmapBlockProps = {
  source: string;
  pending?: boolean;
};

function MarkmapBlockInner({ source, pending }: MarkmapBlockProps) {
  const svgRef = useRef<SVGSVGElement | null>(null);
  const mmRef = useRef<{ fit: () => void; destroy?: () => void } | null>(null);
  const [error, setError] = useState<string | null>(null);
  const [ready, setReady] = useState(false);
  const mountedSource = useRef<string | null>(null);

  useEffect(() => {
    return () => {
      mmRef.current?.destroy?.();
      mmRef.current = null;
    };
  }, []);

  useEffect(() => {
    if (pending) {
      setError(null);
      return;
    }
    if (mountedSource.current === source && mmRef.current) {
      setReady(true);
      return;
    }
    let cancelled = false;
    const timer = window.setTimeout(() => {
      void (async () => {
        try {
          const root = await transformMarkmap(source);
          if (cancelled || !svgRef.current) return;
          mmRef.current?.destroy?.();
          while (svgRef.current.firstChild) {
            svgRef.current.removeChild(svgRef.current.firstChild);
          }
          mmRef.current = await mountMarkmap(svgRef.current, root, {
            zoom: false,
          });
          mountedSource.current = source;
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
    };
  }, [source, pending]);

  return (
    <DiagramFrame
      title="markmap"
      source={source}
      error={error && !pending ? error : null}
      pending={pending}
      extraActions={
        ready && !pending ? (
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
      >
        <svg ref={svgRef} className="h-full w-full" role="img" aria-label="思维导图" />
        {!ready && !error && !pending ? (
          <p className="m-0 text-[11.5px] text-muted">渲染中…</p>
        ) : null}
      </div>
    </DiagramFrame>
  );
}

export const MarkmapBlock = memo(MarkmapBlockInner);
