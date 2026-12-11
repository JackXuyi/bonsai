"use client";

// 产物条与右侧产物面板共用：路径截断、错误文案、打开 / 访达 / 预览 / 下载。
import type { ReactNode } from "react";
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

/** 行内操作：图标为主，悬停 title 显示原来的文字。 */
export const artifactIconBtn =
  "m-0 grid h-7 w-7 flex-none cursor-pointer place-items-center rounded-md border-0 bg-transparent p-0 text-muted hover:bg-accent-wash hover:text-ink focus-visible:text-ink focus-visible:outline-none focus-visible:shadow-focus [&_svg]:h-3.5 [&_svg]:w-3.5 [&_svg]:fill-none [&_svg]:stroke-current [&_svg]:stroke-[1.75] [&_svg]:[stroke-linecap:round] [&_svg]:[stroke-linejoin:round]";

function ArtifactIconButton({
  label,
  testId,
  onClick,
  children,
}: {
  label: string;
  testId?: string;
  onClick: () => void;
  children: ReactNode;
}) {
  return (
    <button
      type="button"
      className={artifactIconBtn}
      aria-label={label}
      title={label}
      data-testid={testId}
      onClick={onClick}
    >
      {children}
    </button>
  );
}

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
      <ArtifactIconButton
        label="打开"
        onClick={() =>
          void artifactOpen(path).catch((e) =>
            toast(artifactErrText(e) || "打不开这个文件")
          )
        }
      >
        <svg viewBox="0 0 24 24" aria-hidden="true">
          <path d="M14 3h7v7" />
          <path d="M10 14 21 3" />
          <path d="M21 14v5a2 2 0 0 1-2 2H5a2 2 0 0 1-2-2V5a2 2 0 0 1 2-2h5" />
        </svg>
      </ArtifactIconButton>
      <ArtifactIconButton
        label={revealLabel}
        onClick={() =>
          void artifactReveal(path).catch((e) =>
            toast(artifactErrText(e) || "无法在访达中显示")
          )
        }
      >
        <svg viewBox="0 0 24 24" aria-hidden="true">
          <path d="M3 7a2 2 0 0 1 2-2h4l2 2h8a2 2 0 0 1 2 2v8a2 2 0 0 1-2 2H5a2 2 0 0 1-2-2z" />
        </svg>
      </ArtifactIconButton>
    </>
  );
}

/** HTML 产物显式「预览」（与点文件名等价）。 */
export function ArtifactPreviewButton({ path }: { path: string }) {
  if (!isHtmlArtifactPath(path)) return null;
  return (
    <ArtifactIconButton
      label="预览"
      testId="artifact-preview-btn"
      onClick={() => useUiStore.getState().setArtifactPreviewPath(path)}
    >
      <svg viewBox="0 0 24 24" aria-hidden="true">
        <path d="M2 12s3.5-7 10-7 10 7 10 7-3.5 7-10 7S2 12 2 12z" />
        <circle cx="12" cy="12" r="3" />
      </svg>
    </ArtifactIconButton>
  );
}

/** 产物路径另存下载（UI 本期挂 HTML）。 */
export function ArtifactDownloadButton({ path }: { path: string }) {
  if (!isHtmlArtifactPath(path)) return null;
  return (
    <ArtifactIconButton
      label="下载"
      testId="artifact-download-btn"
      onClick={() => {
        void runArtifactDownload({ path })
          .then((result) => {
            if (!result) return;
            toast(`已保存到 ${artifactBaseName(result.path)}`);
          })
          .catch((e) => toast(artifactErrText(e) || "保存失败"));
      }}
    >
      <svg viewBox="0 0 24 24" aria-hidden="true">
        <path d="M12 3v12" />
        <path d="m7 10 5 5 5-5" />
        <path d="M5 21h14" />
      </svg>
    </ArtifactIconButton>
  );
}
