"use client";

// 产物条与右侧产物面板共用：路径截断、错误文案、打开 / 访达 / 预览 / 下载。
import {
  artifactOpen,
  artifactReveal,
} from "@/lib/commands";
import {
  isHtmlArtifactPath,
  runArtifactDownload,
} from "@/lib/artifactSave";
import { toast, useUiStore } from "@/lib/stores/uiStore";

export { isHtmlArtifactPath, isArtifactSaveCanceled, runArtifactDownload } from "@/lib/artifactSave";

export function artifactBaseName(path: string): string {
  const parts = path.replace(/\\/g, "/").split("/");
  return parts[parts.length - 1] || path;
}

export function artifactErrText(e: unknown): string {
  const raw = e instanceof Error ? e.message : String(e);
  return raw.includes(":") ? raw.split(":").slice(1).join(":") : raw;
}

const nameButtonClass =
  "m-0 inline max-w-full cursor-pointer truncate border-0 bg-transparent p-0 text-left align-baseline font-[inherit] text-inherit hover:underline focus-visible:underline focus-visible:outline-none";

/** 文件名：打开右侧只读预览。再点同一路径则刷新。 */
export function ArtifactNameButton({ path }: { path: string }) {
  return (
    <button
      type="button"
      className={nameButtonClass}
      title={path}
      onClick={() => useUiStore.getState().setArtifactPreviewPath(path)}
    >
      {artifactBaseName(path)}
    </button>
  );
}

export function ArtifactOpenButtons({
  path,
  revealLabel,
}: {
  path: string;
  revealLabel: string;
}) {
  return (
    <>
      <button
        type="button"
        onClick={() =>
          void artifactOpen(path).catch((e) =>
            toast(artifactErrText(e) || "打不开这个文件")
          )
        }
      >
        打开
      </button>
      <button
        type="button"
        onClick={() =>
          void artifactReveal(path).catch((e) =>
            toast(artifactErrText(e) || "无法在访达中显示")
          )
        }
      >
        {revealLabel}
      </button>
    </>
  );
}

/** HTML 产物显式「预览」（与点文件名等价）。 */
export function ArtifactPreviewButton({ path }: { path: string }) {
  if (!isHtmlArtifactPath(path)) return null;
  return (
    <button
      type="button"
      data-testid="artifact-preview-btn"
      onClick={() => useUiStore.getState().setArtifactPreviewPath(path)}
    >
      预览
    </button>
  );
}

/** 产物路径另存下载（UI 本期挂 HTML）。 */
export function ArtifactDownloadButton({ path }: { path: string }) {
  if (!isHtmlArtifactPath(path)) return null;
  return (
    <button
      type="button"
      data-testid="artifact-download-btn"
      onClick={() => {
        void runArtifactDownload({ path })
          .then((result) => {
            if (!result) return;
            toast(`已保存到 ${artifactBaseName(result.path)}`);
          })
          .catch((e) => toast(artifactErrText(e) || "保存失败"));
      }}
    >
      下载
    </button>
  );
}
