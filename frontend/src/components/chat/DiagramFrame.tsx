"use client";

// mermaid / markmap / html 共用外框：工具条、源码、失败、全屏。
import { useEffect, useId, useState, type ReactNode } from "react";
import { useEscapeKey } from "@/hooks/useEscapeKey";
import { cn } from "@/lib/cn";

export type DiagramFrameProps = {
  title: string;
  source: string;
  error?: string | null;
  pending?: boolean;
  children: ReactNode;
  /** 额外工具条按钮（适应宽度等） */
  extraActions?: ReactNode;
  className?: string;
};

export function DiagramFrame({
  title,
  source,
  error,
  pending,
  children,
  extraActions,
  className,
}: DiagramFrameProps) {
  const [mode, setMode] = useState<"view" | "source">("view");
  const [copied, setCopied] = useState(false);
  const [fullscreen, setFullscreen] = useState(false);
  const titleId = useId();

  useEscapeKey(fullscreen, () => setFullscreen(false));

  useEffect(() => {
    if (!copied) return;
    const t = window.setTimeout(() => setCopied(false), 1500);
    return () => window.clearTimeout(t);
  }, [copied]);

  async function copySource() {
    try {
      await navigator.clipboard.writeText(source);
      setCopied(true);
    } catch {
      setCopied(false);
    }
  }

  // pending（流式）强制源码，避免占位→SVG 高度来回跳打断贴底
  const showSource = mode === "source" || Boolean(error) || Boolean(pending);
  const body = showSource ? (
    <pre className="m-0 max-h-[320px] overflow-auto whitespace-pre-wrap break-words rounded-[8px] bg-bg-sunk px-2.5 py-2 font-mono text-[11.5px] leading-relaxed text-ink">
      {source}
    </pre>
  ) : (
    children
  );

  const frame = (
    <div
      className={cn(
        "my-2 overflow-hidden rounded-[10px] border border-solid border-line bg-card",
        className
      )}
      data-testid="diagram-frame"
    >
      <div className="flex flex-wrap items-center gap-1.5 border-0 border-b border-solid border-line-soft px-2 py-1">
        <span id={titleId} className="mr-auto text-[10.5px] text-muted">
          {title}
          {pending ? " · 生成中" : null}
          {error ? " · 语法有误，已显示源码" : null}
        </span>
        {!error && !pending ? (
          <button
            type="button"
            className={toolBtn}
            onClick={() => setMode((m) => (m === "view" ? "source" : "view"))}
          >
            {mode === "view" ? "源码" : "图"}
          </button>
        ) : null}
        {extraActions}
        <button type="button" className={toolBtn} onClick={() => void copySource()}>
          {copied ? "已复制" : "复制"}
        </button>
        {!error && mode === "view" ? (
          <button
            type="button"
            className={toolBtn}
            onClick={() => setFullscreen(true)}
          >
            全屏
          </button>
        ) : null}
      </div>
      <div className="p-2" aria-labelledby={titleId}>
        {body}
      </div>
    </div>
  );

  if (!fullscreen) return frame;

  return (
    <>
      {frame}
      <div
        className="fixed inset-0 z-[80] flex items-center justify-center bg-[color-mix(in_srgb,var(--ink)_45%,transparent)] p-4"
        role="dialog"
        aria-modal="true"
        aria-label={`${title}全屏`}
        data-testid="diagram-fullscreen"
        onClick={() => setFullscreen(false)}
      >
        <div
          className="flex max-h-[min(92vh,900px)] w-full max-w-[960px] flex-col overflow-hidden rounded-[12px] border border-solid border-line bg-card shadow-2"
          onClick={(e) => e.stopPropagation()}
        >
          <div className="flex items-center gap-2 border-0 border-b border-solid border-line-soft px-3 py-2">
            <span className="mr-auto text-[12px] text-ink">{title}</span>
            <button
              type="button"
              className={toolBtn}
              onClick={() => setFullscreen(false)}
            >
              关闭
            </button>
          </div>
          <div className="min-h-0 flex-1 overflow-auto p-3">{children}</div>
        </div>
      </div>
    </>
  );
}

const toolBtn = cn(
  "m-0 cursor-pointer rounded-[6px] border border-solid border-line bg-transparent px-1.5 py-0.5 font-[inherit] text-[10.5px] text-muted",
  "hover:border-accent hover:text-accent-ink focus-visible:border-accent focus-visible:outline-none"
);
