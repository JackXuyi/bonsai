import { describe, expect, it, vi } from "vitest";
import { render, screen, waitFor } from "@testing-library/react";
import { MarkdownText } from "@/components/chat/MarkdownText";

vi.mock("@/lib/mermaidRender", () => ({
  renderMermaid: vi.fn(async () => '<svg data-testid="mock-mmd"></svg>'),
  resetMermaidTheme: vi.fn(),
}));

vi.mock("@/lib/markmapRender", () => ({
  MARKMAP_TRANSFORMER_PLUGINS: [],
  transformMarkmap: vi.fn(async () => ({ content: "root", children: [] })),
  mountMarkmap: vi.fn(async () => ({ fit: vi.fn(), destroy: vi.fn() })),
}));

vi.mock("@/lib/commands", () => ({
  mediaDataUrl: vi.fn(),
  mediaFetchUrl: vi.fn(async () => "data:image/png;base64,aa"),
}));

describe("MarkdownText", () => {
  it("GFM 表格与粗体", () => {
    const { container } = render(
      <MarkdownText text={"**粗**\n\n| a | b |\n| - | - |\n| 1 | 2 |\n"} />
    );
    expect(container.querySelector("strong")?.textContent).toBe("粗");
    expect(container.querySelector("table")).toBeTruthy();
  });

  it("mermaid 围栏走 DiagramFrame", async () => {
    render(
      <MarkdownText
        text={"```mermaid\nflowchart TD\n  A-->B\n```\n"}
      />
    );
    expect(await screen.findByTestId("diagram-frame")).toBeTruthy();
    await waitFor(() => expect(screen.getByTestId("mermaid-svg")).toBeTruthy());
  });

  it("markmap 围栏挂载", async () => {
    render(
      <MarkdownText text={"```markmap\n# 根\n## 叶\n```\n"} />
    );
    expect(await screen.findByTestId("markmap-host")).toBeTruthy();
  });

  it("流式中 mermaid 不论围栏是否闭合都不出图", async () => {
    const { rerender } = render(
      <MarkdownText
        streaming
        text={"```mermaid\nflowchart TD\n  A"}
      />
    );
    let frame = await screen.findByTestId("diagram-frame");
    expect(frame.textContent).toMatch(/生成中/);
    expect(screen.queryByTestId("mermaid-svg")).toBeNull();

    rerender(
      <MarkdownText
        streaming
        text={"```mermaid\nflowchart TD\n  A-->B\n```\n继续说"}
      />
    );
    frame = await screen.findByTestId("diagram-frame");
    expect(frame.textContent).toMatch(/生成中/);
    expect(screen.queryByTestId("mermaid-svg")).toBeNull();
  });

  it("代码块有复制按钮", () => {
    render(<MarkdownText text={"```ts\nconst a = 1;\n```\n"} />);
    expect(screen.getByTestId("md-code-block").textContent).toContain("复制");
  });

  it("html 围栏沙箱预览", async () => {
    render(<MarkdownText text={'```html\n<p>hi</p>\n```\n'} />);
    const frame = await screen.findByTestId("html-preview-frame");
    expect(frame.getAttribute("sandbox")).toBe("");
  });

  it("单 $ 金额不进公式", () => {
    const { container } = render(<MarkdownText text={"一共 $10 元"} />);
    expect(container.textContent).toContain("$10");
    expect(container.querySelector("math")).toBeNull();
  });
});
