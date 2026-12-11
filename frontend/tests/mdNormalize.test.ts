import { describe, expect, it } from "vitest";
import { normalizeMathDelimiters, openFenceLanguage } from "@/lib/mdNormalize";
import {
  listLocalHtmlImgSrcs,
  prepareHtmlSrcdoc,
  replaceHtmlSrcAttr,
} from "@/lib/htmlPreview";
import { classifyMediaSrc, resolveLocalPath } from "@/lib/mediaUrl";
import { MARKMAP_TRANSFORMER_PLUGINS } from "@/lib/markmapRender";
import {
  isArtifactSaveCanceled,
  isHtmlArtifactPath,
} from "@/lib/artifactSave";

describe("normalizeMathDelimiters", () => {
  it("保留 $$ 块，转义裸 $，展开 \\( \\) / \\[ \\]", () => {
    const out = normalizeMathDelimiters("价 $10；行内 \\(E=mc^2\\)；\n\\[\na+b\n\\]");
    expect(out).toContain("\\$10");
    expect(out).toContain("$E=mc^2$");
    expect(out).toContain("$$\na+b\n$$");
  });

  it("不改代码围栏内的定界符", () => {
    const src = "```js\nconst x = '\\(a\\)';\n```\n\\(b\\)";
    const out = normalizeMathDelimiters(src);
    expect(out).toContain("const x = '\\(a\\)'");
    expect(out).toContain("$b$");
  });
});

describe("openFenceLanguage", () => {
  it("检测未闭合围栏", () => {
    expect(openFenceLanguage("```mermaid\ngraph TD\n")).toBe("mermaid");
    expect(openFenceLanguage("```mermaid\ngraph TD\n```\n")).toBeNull();
  });
});

describe("prepareHtmlSrcdoc", () => {
  it("注入 CSP 并去掉 javascript 链", () => {
    const out = prepareHtmlSrcdoc('<a href="javascript:alert(1)">x</a>');
    expect(out).toContain("Content-Security-Policy");
    expect(out).not.toMatch(/javascript:/i);
  });

  it("收集本地相对图并替换 src", () => {
    const html =
      '<img src="./a.png"><img src="https://x/y.png"><img src="data:image/png;base64,aa">';
    expect(listLocalHtmlImgSrcs(html)).toEqual(["./a.png"]);
    const out = replaceHtmlSrcAttr(html, "./a.png", "data:image/png;base64,zz");
    expect(out).toContain('src="data:image/png;base64,zz"');
    expect(out).toContain('src="https://x/y.png"');
  });
});

describe("artifactSave helpers", () => {
  it("识别 html 路径与取消码", () => {
    expect(isHtmlArtifactPath("notes/a.html")).toBe(true);
    expect(isHtmlArtifactPath("notes/a.HTM")).toBe(true);
    expect(isHtmlArtifactPath("notes/a.md")).toBe(false);
    expect(
      isArtifactSaveCanceled(new Error("artifact_save_canceled"))
    ).toBe(true);
    expect(isArtifactSaveCanceled(new Error("artifact_save_failed:磁盘满"))).toBe(
      false
    );
  });
});

describe("mediaUrl", () => {
  it("分类 src", () => {
    expect(classifyMediaSrc("https://ex.com/a.png")).toBe("remote");
    expect(classifyMediaSrc("data:image/png;base64,aa")).toBe("data");
    expect(classifyMediaSrc("notes/a.png")).toBe("local");
    expect(classifyMediaSrc("javascript:alert(1)")).toBe("blocked");
  });

  it("相对路径拼 baseDir", () => {
    expect(resolveLocalPath("./a.png", "/ws/notes")).toBe("/ws/notes/a.png");
  });
});

describe("markmap plugins", () => {
  it("Transformer 插件列表为空（禁 CDN）", () => {
    expect(MARKMAP_TRANSFORMER_PLUGINS).toEqual([]);
  });
});
