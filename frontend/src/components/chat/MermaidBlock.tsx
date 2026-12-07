"use client";

import { useEffect, useState } from "react";
import { DiagramFrame } from "./DiagramFrame";
import { renderMermaid } from "@/lib/mermaidRender";

export type MermaidBlockProps = {
  source: string;
  /** 流式且围栏未闭合时只显示源码 */
  pending?: boolean;
};

export function MermaidBlock({ source, pending }: MermaidBlockProps) {
  const [svg, setSvg] = useState<string | null>(null);
  const [error, setError] = useState<string | null>(null);

  useEffect(() => {
    if (pending) {
      setSvg(null);
      setError(null);
      return;
    }
    let cancelled = false;
    const timer = window.setTimeout(() => {
      void renderMermaid(source)
        .then((out) => {
          if (cancelled) return;
          setSvg(out);
          setError(null);
        })
        .catch((e: unknown) => {
          if (cancelled) return;
          const msg = e instanceof Error ? e.message : String(e);
          console.warn("[mermaid]", msg);
          setSvg(null);
          setError(msg || "parse");
        });
    }, 300);
    return () => {
      cancelled = true;
      window.clearTimeout(timer);
    };
  }, [source, pending]);

  return (
    <DiagramFrame
      title="mermaid"
      source={source}
      error={error}
      pending={pending}
    >
      {svg ? (
        <div
          className="overflow-x-auto [&_svg]:mx-auto [&_svg]:max-w-full"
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
