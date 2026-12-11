"use client";

// 产物只读预览（plan-artifact-preview）。一次一个路径；不编辑。
import { useEffect, useState, type ReactNode } from "react";
import {
  artifactBaseName,
  artifactErrText,
} from "@/components/chat/ArtifactActions";
import { chatMdProse } from "@/components/chat/bubbleClasses";
import { HtmlPreviewFrame } from "@/components/chat/HtmlPreviewFrame";
import { MarkdownText } from "@/components/chat/MarkdownText";
import { StatePanel } from "@/components/ui/StatePanel";
import { useEscapeKey } from "@/hooks/useEscapeKey";
import {
  ARTIFACT_PREVIEW_HTML_MIN_WIDTH,
  useArtifactPreviewWidth,
} from "@/hooks/useArtifactPreviewWidth";
import {
  isArtifactSaveCanceled,
  runArtifactDownload,
} from "@/lib/artifactSave";
import { artifactOpen, artifactPreview, artifactReveal } from "@/lib/commands";
import { cn } from "@/lib/cn";
import { toast, useUiStore } from "@/lib/stores/uiStore";
import { inTauri } from "@/lib/tauriInvoke";
import type { ArtifactPreview as ArtifactPreviewData } from "@/lib/types";

export type ArtifactPreviewLayout = "dock" | "overlay";

const PREVIEW_QUERY = "(min-width: 880px)";

const iconSvgClass =
  "h-[14px] w-[14px] fill-none stroke-current stroke-[1.75] [stroke-linecap:round] [stroke-linejoin:round]";

const iconBtnClass =
  "m-0 grid h-7 w-7 flex-none cursor-pointer place-items-center rounded-[7px] border-0 bg-transparent p-0 text-muted transition-[color,background] duration-[140ms] ease-[ease] hover:bg-accent-wash hover:text-ink focus-visible:text-ink focus-visible:outline-none focus-visible:shadow-focus motion-reduce:transition-none";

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
  testId,
  pressed,
}: {
  label: string;
  onClick: () => void;
  children: ReactNode;
  testId?: string;
  pressed?: boolean;
}) {
  return (
    <button
      type="button"
      className={cn(iconBtnClass, pressed && "bg-accent-wash text-accent-ink")}
      aria-label={label}
      title={label}
      aria-pressed={pressed}
      data-testid={testId}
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
  const [htmlSource, setHtmlSource] = useState(false);
  const [htmlCopied, setHtmlCopied] = useState(false);
  const { width, resizing, startResize, preferMinWidth } =
    useArtifactPreviewWidth();

  useEffect(() => {
    setExpanded(false);
    setHtmlSource(false);
    setHtmlCopied(false);
  }, [path, reload]);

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

  useEffect(() => {
    if (data?.kind === "html") {
      preferMinWidth(ARTIFACT_PREVIEW_HTML_MIN_WIDTH);
    }
  }, [data?.kind, preferMinWidth]);

  useEffect(() => {
    if (!htmlCopied) return;
    const timer = window.setTimeout(() => setHtmlCopied(false), 1500);
    return () => window.clearTimeout(timer);
  }, [htmlCopied]);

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

  async function copyHtmlSource() {
    try {
      await navigator.clipboard.writeText(data?.text ?? "");
      setHtmlCopied(true);
    } catch {
      setHtmlCopied(false);
    }
  }

  function onDownload() {
    void runArtifactDownload({ path })
      .then((result) => {
        if (!result) return;
        toast(`已保存到 ${artifactBaseName(result.path)}`);
      })
      .catch((e) => {
        if (!isArtifactSaveCanceled(e)) {
          toast(artifactErrText(e) || "保存失败");
        }
      });
  }

  const title = data?.name || artifactBaseName(path);
  const isHtml = data?.kind === "html";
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
      data-kind={data?.kind ?? (loading ? "loading" : error ? "error" : undefined)}
      aria-label="产物预览"
      className={cn(
        "artifact-preview flex flex-none flex-col self-stretch overflow-hidden border-0 border-l border-solid border-line-soft bg-[color-mix(in_srgb,var(--card)_68%,var(--bg))] pt-3",
        isHtml ? "gap-0 px-0 pb-0" : "gap-2 px-[14px] pb-[14px]",
        chatMdProse,
        // 样式表里 .relative 在 .fixed 之后，两者同时在时全屏定位不生效。
        !(expanded || layout === "overlay") && "relative",
        layout === "overlay" &&
          !expanded &&
          "fixed bottom-0 right-0 top-0 z-[31] border-line bg-card shadow-[-8px_0_24px_rgba(20,24,34,0.1)]",
        expanded &&
          "fixed inset-0 z-40 max-w-none border-l-0 bg-card px-[22px] pb-5 pt-4 shadow-none",
        expanded && isHtml && "px-0 pb-0"
      )}
      style={paneWidth ? { width: paneWidth } : undefined}
    >
      {!expanded ? (
        <button
          type="button"
          className={cn(
            "absolute bottom-0 left-0 top-0 z-[2] m-0 w-1.5 cursor-col-resize touch-none border-0 bg-transparent p-0 hover:bg-[color-mix(in_srgb,var(--accent)_35%,transparent)] focus-visible:bg-[color-mix(in_srgb,var(--accent)_35%,transparent)] focus-visible:outline-none",
            resizing && "bg-[color-mix(in_srgb,var(--accent)_35%,transparent)]"
          )}
          data-testid="artifact-preview-resizer"
          aria-label="调整预览宽度"
          title="拖拽调整宽度"
          onMouseDown={(e) => {
            e.preventDefault();
            startResize(e.clientX);
          }}
        />
      ) : null}
      <header
        className={cn(
          "flex flex-none items-center justify-between gap-2 py-0.5",
          isHtml ? "border-0 border-b border-solid border-line-soft px-3.5 pb-2" : "pl-1 pr-0.5"
        )}
      >
        <p
          className="m-0 min-w-0 flex-[1_1_8rem] overflow-hidden text-ellipsis whitespace-nowrap text-[12.5px] font-[650] text-ink"
          title={path}
        >
          {title}
        </p>
        <div className="flex flex-none flex-nowrap justify-end gap-px">
          {isHtml ? (
            <>
              <PreviewIconBtn
                label={htmlSource ? "预览" : "源码"}
                pressed={htmlSource}
                testId="html-pane-toggle-source"
                onClick={() => setHtmlSource((on) => !on)}
              >
                {htmlSource ? (
                  <svg viewBox="0 0 24 24" aria-hidden="true" className={iconSvgClass}>
                    <path d="M2 12s3.5-6 10-6 10 6 10 6-3.5 6-10 6S2 12 2 12z" />
                    <circle cx="12" cy="12" r="2.5" />
                  </svg>
                ) : (
                  <svg viewBox="0 0 24 24" aria-hidden="true" className={iconSvgClass}>
                    <path d="m8 8-4 4 4 4" />
                    <path d="m16 8 4 4-4 4" />
                  </svg>
                )}
              </PreviewIconBtn>
              <PreviewIconBtn
                label={htmlCopied ? "已复制" : "复制"}
                onClick={() => void copyHtmlSource()}
              >
                {htmlCopied ? (
                  <svg viewBox="0 0 24 24" aria-hidden="true" className={iconSvgClass}>
                    <path d="M20 6 9 17l-5-5" />
                  </svg>
                ) : (
                  <svg viewBox="0 0 24 24" aria-hidden="true" className={iconSvgClass}>
                    <rect x="9" y="9" width="13" height="13" rx="2" />
                    <path d="M5 15H4a2 2 0 0 1-2-2V4a2 2 0 0 1 2-2h9a2 2 0 0 1 2 2v1" />
                  </svg>
                )}
              </PreviewIconBtn>
            </>
          ) : null}
          <PreviewIconBtn label="打开" onClick={onOpen}>
            <svg viewBox="0 0 24 24" aria-hidden="true" className={iconSvgClass}>
              <path d="M14 3h7v7" />
              <path d="M10 14 21 3" />
              <path d="M21 14v5a2 2 0 0 1-2 2H5a2 2 0 0 1-2-2V5a2 2 0 0 1 2-2h5" />
            </svg>
          </PreviewIconBtn>
          <PreviewIconBtn label="访达显示" onClick={onReveal}>
            <svg viewBox="0 0 24 24" aria-hidden="true" className={iconSvgClass}>
              <path d="M3 7a2 2 0 0 1 2-2h4l2 2h8a2 2 0 0 1 2 2v8a2 2 0 0 1-2 2H5a2 2 0 0 1-2-2z" />
            </svg>
          </PreviewIconBtn>
          <PreviewIconBtn label="下载" onClick={onDownload}>
            <svg viewBox="0 0 24 24" aria-hidden="true" className={iconSvgClass}>
              <path d="M12 3v12" />
              <path d="m7 10 5 5 5-5" />
              <path d="M5 21h14" />
            </svg>
          </PreviewIconBtn>
          <PreviewIconBtn label="再改一版" onClick={onRevise}>
            <svg viewBox="0 0 24 24" aria-hidden="true" className={iconSvgClass}>
              <path d="M12 20h9" />
              <path d="M16.5 3.5a2.1 2.1 0 0 1 3 3L7 19l-4 1 1-4z" />
            </svg>
          </PreviewIconBtn>
          <PreviewIconBtn
            label={expanded ? "退出全屏" : "全屏"}
            onClick={() => setExpanded((v) => !v)}
          >
            {expanded ? (
              <svg viewBox="0 0 24 24" aria-hidden="true" className={iconSvgClass}>
                <path d="M8 3v3a2 2 0 0 1-2 2H3" />
                <path d="M21 8h-3a2 2 0 0 1-2-2V3" />
                <path d="M3 16h3a2 2 0 0 1 2 2v3" />
                <path d="M16 21v-3a2 2 0 0 1 2-2h3" />
              </svg>
            ) : (
              <svg viewBox="0 0 24 24" aria-hidden="true" className={iconSvgClass}>
                <path d="M15 3h6v6" />
                <path d="M9 21H3v-6" />
                <path d="M21 3l-7 7" />
                <path d="M3 21l7-7" />
              </svg>
            )}
          </PreviewIconBtn>
          <PreviewIconBtn label="关闭" onClick={onClose}>
            <svg viewBox="0 0 24 24" aria-hidden="true" className={iconSvgClass}>
              <path d="M18 6 6 18" />
              <path d="m6 6 12 12" />
            </svg>
          </PreviewIconBtn>
        </div>
      </header>
      <div
        className={cn(
          "relative flex min-h-0 flex-1 flex-col",
          isHtml
            ? "overflow-hidden"
            : "overflow-y-auto px-1 pb-0 pt-0.5 [scrollbar-width:none] [&::-webkit-scrollbar]:hidden",
          expanded && !isHtml && "mx-auto w-full max-w-[820px] px-2 pt-2"
        )}
      >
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
          <MarkdownText
            text={data.text ?? ""}
            baseDir={data.path.replace(/[/\\][^/\\]+$/, "")}
          />
        ) : data?.kind === "html" ? (
          <HtmlPreviewFrame
            source={data.text ?? ""}
            variant="pane"
            sourceMode={htmlSource ? "source" : "view"}
            path={data.path}
            baseDir={data.path.replace(/[/\\][^/\\]+$/, "")}
          />
        ) : data?.kind === "image" && data.data_url ? (
          // eslint-disable-next-line @next/next/no-img-element
          <img
            src={data.data_url}
            alt={data.name}
            className="max-h-[min(70vh,640px)] max-w-full object-contain"
            data-testid="artifact-preview-image"
          />
        ) : (
          <pre className="m-0 whitespace-pre-wrap break-words font-mono text-[12.5px] leading-relaxed text-ink">
            {data?.text ?? ""}
          </pre>
        )}
        {data?.truncated ? (
          <p
            className={cn(
              "text-xs leading-relaxed text-muted",
              isHtml
                ? "absolute bottom-2 left-2 right-2 z-[1] mb-0 rounded-[8px] border border-solid border-line bg-card/95 px-2 py-1.5"
                : "mb-0 mt-3"
            )}
          >
            只显示开头，完整文件请打开
          </p>
        ) : null}
      </div>
    </aside>
  );
}
