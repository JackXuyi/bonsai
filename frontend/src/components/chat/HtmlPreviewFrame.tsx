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

export type HtmlPreviewFrameProps = {
  source: string;
  pending?: boolean;
  /** 产物面板可加高 */
  tall?: boolean;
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
  baseDir,
  path,
}: HtmlPreviewFrameProps) {
  const [srcdoc, setSrcdoc] = useState(() => prepareHtmlSrcdoc(source));
  const [saving, setSaving] = useState(false);

  useEffect(() => {
    let cancelled = false;
    void prepareHtmlSrcdocWithMedia(source, baseDir).then((doc) => {
      if (!cancelled) setSrcdoc(doc);
    });
    return () => {
      cancelled = true;
    };
  }, [source, baseDir]);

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

  return (
    <DiagramFrame
      title="html"
      source={source}
      pending={pending}
      extraActions={
        // 产物预览头已有「下载」；围栏无 path 时在工具条提供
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
