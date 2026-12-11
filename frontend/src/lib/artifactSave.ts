// 产物 / 围栏另存（plan-html-preview M3）。

import { artifactSaveAs, artifactSaveText } from "@/lib/commands";
import type { ArtifactSaveResult } from "@/lib/types";

export function isHtmlArtifactPath(path: string): boolean {
  return /\.html?$/i.test(path.trim());
}

export function isArtifactSaveCanceled(e: unknown): boolean {
  const raw = e instanceof Error ? e.message : String(e ?? "");
  return raw.includes("artifact_save_canceled");
}

/** 有 path 走路径复制；否则把 content 另存为 .html。取消返回 null。 */
export async function runArtifactDownload(opts: {
  path?: string;
  content?: string;
  suggestedName?: string;
}): Promise<ArtifactSaveResult | null> {
  try {
    if (opts.path?.trim()) {
      return await artifactSaveAs(opts.path.trim());
    }
    const content = opts.content ?? "";
    return await artifactSaveText(
      content,
      opts.suggestedName ?? "preview.html"
    );
  } catch (e) {
    if (isArtifactSaveCanceled(e)) return null;
    throw e;
  }
}
