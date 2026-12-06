"use client";

// 产物只读预览（plan-artifact-preview）。一次一个路径；不编辑。
import { useEffect, useState, type ReactNode } from "react";
import {
  artifactBaseName,
  artifactErrText,
} from "@/components/chat/ArtifactActions";
import { MarkdownText } from "@/components/chat/MarkdownText";
import { StatePanel } from "@/components/ui/StatePanel";
import { useEscapeKey } from "@/hooks/useEscapeKey";
import { useArtifactPreviewWidth } from "@/hooks/useArtifactPreviewWidth";
import { artifactOpen, artifactPreview, artifactReveal } from "@/lib/commands";
import { toast, useUiStore } from "@/lib/stores/uiStore";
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

function PreviewIconBtn({
  label,
  onClick,
  children,
}: {
  label: string;
  onClick: () => void;
  children: ReactNode;
}) {
  return (
    <button
      type="button"
      className="artifact-preview-icon"
      aria-label={label}
      title={label}
      onClick={onClick}
    >
      {children}
    </button>
  );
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
  const [expanded, setExpanded] = useState(false);
  const { width, startResize } = useArtifactPreviewWidth();

  useEffect(() => {
    setExpanded(false);
  }, [path]);

  useEscapeKey(expanded, () => setExpanded(false));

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

  function onOpen() {
    void artifactOpen(path).catch((e) =>
      toast(artifactErrText(e) || "打不开这个文件")
    );
  }

  function onReveal() {
    void artifactReveal(path).catch((e) =>
      toast(artifactErrText(e) || "无法在访达中显示")
    );
  }

  function onRevise() {
    useUiStore.getState().setComposerPrefill(`按这个再改一版：${path}`);
  }

  const title = data?.name || artifactBaseName(path);
  const paneWidth = expanded
    ? undefined
    : layout === "overlay"
      ? `min(calc(100% - 48px), ${width}px)`
      : `${width}px`;

  return (
    <aside
      data-testid="artifact-preview"
      data-layout={layout}
      data-expanded={expanded ? "true" : "false"}
      aria-label="产物预览"
      className={`artifact-preview${expanded ? " is-expanded" : ""}`}
      style={paneWidth ? { width: paneWidth } : undefined}
    >
      {!expanded ? (
        <button
          type="button"
          className="artifact-preview-resizer"
          data-testid="artifact-preview-resizer"
          aria-label="调整预览宽度"
          title="拖拽调整宽度"
          onMouseDown={(e) => {
            e.preventDefault();
            startResize(e.clientX);
          }}
        />
      ) : null}
      <header className="artifact-preview-head">
        <p className="artifact-preview-title" title={path}>
          {title}
        </p>
        <div className="artifact-preview-actions">
          <PreviewIconBtn label="打开" onClick={onOpen}>
            <svg viewBox="0 0 24 24" aria-hidden="true">
              <path d="M14 3h7v7" />
              <path d="M10 14 21 3" />
              <path d="M21 14v5a2 2 0 0 1-2 2H5a2 2 0 0 1-2-2V5a2 2 0 0 1 2-2h5" />
            </svg>
          </PreviewIconBtn>
          <PreviewIconBtn label="访达显示" onClick={onReveal}>
            <svg viewBox="0 0 24 24" aria-hidden="true">
              <path d="M3 7a2 2 0 0 1 2-2h4l2 2h8a2 2 0 0 1 2 2v8a2 2 0 0 1-2 2H5a2 2 0 0 1-2-2z" />
            </svg>
          </PreviewIconBtn>
          <PreviewIconBtn label="再改一版" onClick={onRevise}>
            <svg viewBox="0 0 24 24" aria-hidden="true">
              <path d="M12 20h9" />
              <path d="M16.5 3.5a2.1 2.1 0 0 1 3 3L7 19l-4 1 1-4z" />
            </svg>
          </PreviewIconBtn>
          <PreviewIconBtn
            label={expanded ? "退出全屏" : "全屏"}
            onClick={() => setExpanded((v) => !v)}
          >
            {expanded ? (
              <svg viewBox="0 0 24 24" aria-hidden="true">
                <path d="M8 3v3a2 2 0 0 1-2 2H3" />
                <path d="M21 8h-3a2 2 0 0 1-2-2V3" />
                <path d="M3 16h3a2 2 0 0 1 2 2v3" />
                <path d="M16 21v-3a2 2 0 0 1 2-2h3" />
              </svg>
            ) : (
              <svg viewBox="0 0 24 24" aria-hidden="true">
                <path d="M15 3h6v6" />
                <path d="M9 21H3v-6" />
                <path d="M21 3l-7 7" />
                <path d="M3 21l7-7" />
              </svg>
            )}
          </PreviewIconBtn>
          <PreviewIconBtn label="关闭" onClick={onClose}>
            <svg viewBox="0 0 24 24" aria-hidden="true">
              <path d="M18 6 6 18" />
              <path d="m6 6 12 12" />
            </svg>
          </PreviewIconBtn>
        </div>
      </header>
      <div className="artifact-preview-body">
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
