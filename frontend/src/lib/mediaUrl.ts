// Markdown 图片 src 分类 + invoke 封装（plan-md-rich-render M4）。

import { mediaDataUrl, mediaFetchUrl } from "@/lib/commands";

export type MediaKind = "data" | "remote" | "local" | "asset" | "blocked";

export function classifyMediaSrc(src: string): MediaKind {
  const s = src.trim();
  if (!s) return "blocked";
  if (/^data:image\//i.test(s)) return "data";
  if (/^(asset:|blob:)/i.test(s)) return "asset";
  if (/^https?:\/\//i.test(s)) return "remote";
  if (/^[a-z][a-z0-9+.-]*:/i.test(s)) return "blocked";
  return "local";
}

/** 相对路径拼到 baseDir；无 baseDir 时原样交给 Rust（相对工作区根）。 */
export function resolveLocalPath(src: string, baseDir?: string): string {
  const s = src.trim();
  if (!baseDir || s.startsWith("/") || /^[a-zA-Z]:[\\/]/.test(s)) return s;
  const base = baseDir.replace(/[/\\]+$/, "");
  return `${base}/${s.replace(/^\.\//, "")}`;
}

export async function loadMediaSrc(
  src: string,
  baseDir?: string
): Promise<string> {
  const kind = classifyMediaSrc(src);
  if (kind === "data" || kind === "asset") return src.trim();
  if (kind === "blocked") throw new Error("media_blocked:不支持的图片地址");
  if (kind === "remote") return mediaFetchUrl(src.trim());
  return mediaDataUrl(resolveLocalPath(src, baseDir));
}

export function mediaErrText(err: unknown): string {
  const raw = err instanceof Error ? err.message : String(err ?? "");
  const i = raw.indexOf(":");
  if (i > 0 && i < 40) return raw.slice(i + 1) || raw;
  return raw || "图片加载失败";
}
