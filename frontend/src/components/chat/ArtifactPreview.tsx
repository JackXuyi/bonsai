"use client";

// 产物只读预览（plan-artifact-preview）。一次一个路径；不编辑。
import { useEffect, useState } from "react";
import {
  ArtifactOpenButtons,
  artifactBaseName,
  artifactErrText,
} from "@/components/chat/ArtifactActions";
import { MarkdownText } from "@/components/chat/MarkdownText";
import { StatePanel } from "@/components/ui/StatePanel";
import { artifactPreview } from "@/lib/commands";
import { cn } from "@/lib/cn";
import { useUiStore } from "@/lib/stores/uiStore";
import { inTauri } from "@/lib/tauriInvoke";
import type { ArtifactPreview as ArtifactPreviewData } from "@/lib/types";

export type ArtifactPreviewLayout = "dock" | "overlay";

const PREVIEW_QUERY = "(min-width: 880px)";

export function readPreviewWide(): boolean {
  if (typeof window === "undefined" || typeof window.matchMedia !== "function") {
    return true;
  }
  return window.matchMedia(PREVIEW_QUERY).matches;
}

/** 宽窗并列栏；窄窗浮层。matchMedia 缺失时按宽窗，避免测试环境抛错。 */
export function usePreviewWide(): boolean {
  const [wide, setWide] = useState(readPreviewWide);
  useEffect(() => {
    if (typeof window.matchMedia !== "function") return;
    const mq = window.matchMedia(PREVIEW_QUERY);
    const apply = () => setWide(mq.matches);
    apply();
    mq.addEventListener("change", apply);
    return () => mq.removeEventListener("change", apply);
  }, []);
  return wide;
}

export function ArtifactPreview({
  path,
  reload,
  layout,
  onClose,
}: {
  path: string;
  reload: number;
  layout: ArtifactPreviewLayout;
  onClose: () => void;
}) {
  const [data, setData] = useState<ArtifactPreviewData | null>(null);
  const [error, setError] = useState<string | null>(null);
  const [loading, setLoading] = useState(true);

  useEffect(() => {
    if (!inTauri) {
      setLoading(false);
      setData(null);
      setError("预览只在应用里可用");
      return;
    }
    let cancelled = false;
    setLoading(true);
    setData(null);
    setError(null);
    void artifactPreview(path)
      .then((row) => {
        if (cancelled) return;
        setData(row);
        setError(null);
        setLoading(false);
      })
      .catch((e) => {
        if (cancelled) return;
        setData(null);
        setError(artifactErrText(e) || "预览失败");
        setLoading(false);
      });
    return () => {
      cancelled = true;
    };
  }, [path, reload]);

  function onRevise() {
    useUiStore.getState().setComposerPrefill(`按这个再改一版：${path}`);
  }

  const title = data?.name || artifactBaseName(path);

  return (
    <aside
      data-testid="artifact-preview"
      data-layout={layout}
      aria-label="产物预览"
      className={cn(
        "artifact-preview flex min-h-0 flex-col bg-bg",
        layout === "dock"
          ? "w-[380px] shrink-0 border-l border-solid border-line"
          : "absolute bottom-0 right-0 top-0 z-30 w-[min(calc(100%-48px),380px)] border-l border-solid border-line shadow-2"
      )}
    >
      <header className="flex shrink-0 flex-col gap-2 border-b border-solid border-line px-3 py-2.5">
        <p className="m-0 truncate text-[13px] font-medium text-ink" title={path}>
          {title}
        </p>
        <div className="artifact-actions">
          <ArtifactOpenButtons path={path} revealLabel="访达显示" />
          <button type="button" onClick={onRevise}>
            再改一版
          </button>
          <button type="button" onClick={onClose}>
            关闭
          </button>
        </div>
      </header>
      <div className="min-h-0 flex-1 overflow-y-auto px-3 py-3">
        {loading ? (
          <StatePanel kind="loading" title="正在读取" />
        ) : error ? (
          <div data-testid="artifact-preview-error">
            <StatePanel kind="error" title={error} />
          </div>
        ) : data?.kind === "unsupported" ? (
          <p
            className="m-0 text-[13px] leading-relaxed text-muted"
            data-testid="artifact-preview-unsupported"
          >
            这个文件不在应用里预览
          </p>
        ) : data?.kind === "markdown" ? (
          <MarkdownText text={data.text ?? ""} />
        ) : (
          <pre className="m-0 whitespace-pre-wrap break-words font-mono text-[12.5px] leading-relaxed text-ink">
            {data?.text ?? ""}
          </pre>
        )}
        {data?.truncated ? (
          <p className="mb-0 mt-3 text-xs leading-relaxed text-muted">
            只显示开头，完整文件请打开
          </p>
        ) : null}
      </div>
    </aside>
  );
}
