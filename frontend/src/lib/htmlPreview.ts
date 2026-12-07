// HTML 沙箱 srcdoc 预处理（plan-md-rich-render M5）。

const INJECT_CSP =
  "<meta http-equiv=\"Content-Security-Policy\" content=\"default-src 'none'; img-src data: blob:; style-src 'unsafe-inline'; font-src data:; base-uri 'none'; form-action 'none\">";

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
