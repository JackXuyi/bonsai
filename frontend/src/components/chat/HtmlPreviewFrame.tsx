"use client";

import { useEffect, useState } from "react";
import { DiagramFrame } from "./DiagramFrame";
import { artifactErrText } from "@/components/chat/ArtifactActions";
import {
  isArtifactSaveCanceled,
  runArtifactDownload,
} from "@/lib/artifactSave";
import {
  prepareHtmlSrcdoc,
  prepareHtmlSrcdocWithMedia,
} from "@/lib/htmlPreview";
import { cn } from "@/lib/cn";
import { toast } from "@/lib/stores/uiStore";

export type HtmlPreviewVariant = "card" | "pane";

export type HtmlPreviewFrameProps = {
  source: string;
  pending?: boolean;
  /** 气泡卡片加高（仅 variant=card） */
  tall?: boolean;
  /** card=气泡卡片；pane=产物栏铺满（plan-html-preview v2） */
  variant?: HtmlPreviewVariant;
  /** 相对图解析基准目录（产物父路径） */
  baseDir?: string;
  /** 有路径时下载走 save_as；否则另存源码 */
  path?: string;
};

const toolBtn = cn(
  "m-0 cursor-pointer rounded-[6px] border border-solid border-line bg-transparent px-1.5 py-0.5 font-[inherit] text-[10.5px] text-muted",
  "hover:border-accent hover:text-accent-ink focus-visible:border-accent focus-visible:outline-none",
  "disabled:cursor-default disabled:opacity-50"
);

export function HtmlPreviewFrame({
  source,
  pending,
  tall,
  variant = "card",
  baseDir,
  path,
}: HtmlPreviewFrameProps) {
  const [srcdoc, setSrcdoc] = useState(() => prepareHtmlSrcdoc(source));
  const [saving, setSaving] = useState(false);
  const [mode, setMode] = useState<"view" | "source">("view");
  const [copied, setCopied] = useState(false);

  useEffect(() => {
    setMode("view");
  }, [source, baseDir, path]);

  useEffect(() => {
    let cancelled = false;
    void prepareHtmlSrcdocWithMedia(source, baseDir).then((doc) => {
      if (!cancelled) setSrcdoc(doc);
    });
    return () => {
      cancelled = true;
    };
  }, [source, baseDir]);

  useEffect(() => {
    if (!copied) return;
    const t = window.setTimeout(() => setCopied(false), 1500);
    return () => window.clearTimeout(t);
  }, [copied]);

  async function onDownload() {
    if (pending || saving) return;
    setSaving(true);
    try {
      const result = await runArtifactDownload({ path, content: source });
      if (result) {
        const name = result.path.replace(/^.*[/\\]/, "") || result.path;
        toast(`已保存到 ${name}`);
      }
    } catch (e) {
      if (!isArtifactSaveCanceled(e)) {
        toast(artifactErrText(e) || "保存失败");
      }
    } finally {
      setSaving(false);
    }
  }

  async function copySource() {
    try {
      await navigator.clipboard.writeText(source);
      setCopied(true);
    } catch {
      setCopied(false);
    }
  }

  if (variant === "pane") {
    const showSource = mode === "source" || Boolean(pending);
    return (
      <div
        className="relative flex h-full min-h-0 w-full flex-1 flex-col"
        data-testid="html-preview-pane"
        data-variant="pane"
      >
        {!pending ? (
          <div className="flex flex-none flex-wrap items-center gap-1.5 border-0 border-b border-solid border-line-soft px-1 py-1">
            <button
              type="button"
              className={toolBtn}
              onClick={() =>
                setMode((m) => (m === "view" ? "source" : "view"))
              }
              data-testid="html-pane-toggle-source"
            >
              {mode === "view" ? "源码" : "预览"}
            </button>
            <button
              type="button"
              className={toolBtn}
              onClick={() => void copySource()}
            >
              {copied ? "已复制" : "复制"}
            </button>
          </div>
        ) : null}
        <div className="relative min-h-0 flex-1 overflow-hidden">
          {showSource ? (
            <pre
              className="m-0 h-full overflow-auto whitespace-pre-wrap break-words bg-bg-sunk px-2.5 py-2 font-mono text-[11.5px] leading-relaxed text-ink"
              data-testid="html-pane-source"
            >
              {source}
            </pre>
          ) : (
            <iframe
              title="HTML 预览"
              sandbox=""
              srcDoc={srcdoc}
              className="absolute inset-0 m-0 h-full w-full border-0 bg-card"
              data-testid="html-preview-frame"
            />
          )}
        </div>
      </div>
    );
  }

  return (
    <DiagramFrame
      title="html"
      source={source}
      pending={pending}
      extraActions={
        !pending && !path ? (
          <button
            type="button"
            className={toolBtn}
            disabled={saving || !source.trim()}
            onClick={() => void onDownload()}
            data-testid="html-preview-download"
          >
            {saving ? "保存中…" : "下载"}
          </button>
        ) : null
      }
    >
      <iframe
        title="HTML 预览"
        sandbox=""
        srcDoc={srcdoc}
        className={
          tall
            ? "m-0 h-[min(70vh,640px)] w-full border-0 bg-card"
            : "m-0 h-[320px] w-full border-0 bg-card"
        }
        data-testid="html-preview-frame"
      />
    </DiagramFrame>
  );
}
