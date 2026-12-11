// HTML 沙箱 srcdoc 预处理（plan-md-rich-render M5 / plan-html-preview M1）。

import { classifyMediaSrc, loadMediaSrc } from "@/lib/mediaUrl";

const INJECT_CSP =
  "<meta http-equiv=\"Content-Security-Policy\" content=\"default-src 'none'; img-src data: blob:; style-src 'unsafe-inline'; font-src data:; base-uri 'none'; form-action 'none\">";

/** 单页最多解析的相对图数量。 */
export const MAX_HTML_LOCAL_IMAGES = 32;

const IMG_SRC_ATTR_RE =
  /<(?:img|source)\b[^>]*?\bsrc\s*=\s*(["'])([^"']*)\1/gi;

/** 注入收紧 CSP；去掉 refresh 与 javascript: 链接（sandbox 是主防线）。 */
export function prepareHtmlSrcdoc(raw: string): string {
  let html = raw
    .replace(/<meta\s+http-equiv\s*=\s*["']?refresh["']?[^>]*>/gi, "")
    .replace(/\shref\s*=\s*["']?\s*javascript:[^"'>\s]*/gi, ' href="#"')
    .replace(/\ssrc\s*=\s*["']?\s*javascript:[^"'>\s]*/gi, "");

  if (/http-equiv\s*=\s*["']?Content-Security-Policy/i.test(html)) {
    return html;
  }
  if (/<head[\s>]/i.test(html)) {
    return html.replace(/<head([^>]*)>/i, `<head$1>${INJECT_CSP}`);
  }
  if (/<html[\s>]/i.test(html)) {
    return html.replace(
      /<html([^>]*)>/i,
      `<html$1><head>${INJECT_CSP}</head>`
    );
  }
  return `<!DOCTYPE html><html><head>${INJECT_CSP}</head><body>${html}</body></html>`;
}

/** 收集 HTML 内本地相对 / 绝对路径图 src（去重，上限 32）。 */
export function listLocalHtmlImgSrcs(html: string): string[] {
  const seen = new Set<string>();
  const out: string[] = [];
  IMG_SRC_ATTR_RE.lastIndex = 0;
  let m: RegExpExecArray | null;
  while ((m = IMG_SRC_ATTR_RE.exec(html)) !== null) {
    const src = m[2]?.trim() ?? "";
    if (!src || seen.has(src)) continue;
    if (classifyMediaSrc(src) !== "local") continue;
    seen.add(src);
    out.push(src);
    if (out.length >= MAX_HTML_LOCAL_IMAGES) break;
  }
  return out;
}

function escapeRegExp(s: string): string {
  return s.replace(/[.*+?^${}()|[\]\\]/g, "\\$&");
}

/** 仅替换 src="…" / src='…' 属性值。 */
export function replaceHtmlSrcAttr(
  html: string,
  from: string,
  to: string
): string {
  const esc = escapeRegExp(from);
  return html
    .replace(new RegExp(`(\\bsrc\\s*=\\s*")${esc}(")`, "gi"), `$1${to}$2`)
    .replace(new RegExp(`(\\bsrc\\s*=\\s*')${esc}(')`, "gi"), `$1${to}$2`);
}

/**
 * 相对本地图经 media_data_url 换成 data: 后再注入 CSP。
 * 单图失败不影响整页；下载仍用原始源码，不走本函数结果。
 */
export async function prepareHtmlSrcdocWithMedia(
  raw: string,
  baseDir?: string
): Promise<string> {
  const srcs = listLocalHtmlImgSrcs(raw);
  if (srcs.length === 0) return prepareHtmlSrcdoc(raw);

  const map = new Map<string, string>();
  await Promise.all(
    srcs.map(async (src) => {
      try {
        const data = await loadMediaSrc(src, baseDir);
        map.set(src, data);
      } catch {
        // 保留原 src；沙箱 CSP 会挡住相对路径，不拖垮整页
      }
    })
  );

  let html = raw;
  for (const [src, data] of map) {
    html = replaceHtmlSrcAttr(html, src, data);
  }
  return prepareHtmlSrcdoc(html);
}
