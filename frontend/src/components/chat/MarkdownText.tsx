"use client";

// 气泡 / 产物 / skill 共用 markdown 富渲染（plan-md-rich-render v2）。
import {
  isValidElement,
  type ReactNode,
  type ComponentPropsWithoutRef,
} from "react";
import ReactMarkdown from "react-markdown";
import remarkGfm from "remark-gfm";
import remarkMath from "remark-math";
import rehypeKatex from "rehype-katex";
import rehypeHighlight from "rehype-highlight";
import { MarkdownCodeBlock } from "./MarkdownCodeBlock";
import { MarkdownImage } from "./MarkdownImage";
import { normalizeMathDelimiters, openFenceLanguage } from "@/lib/mdNormalize";

export type MarkdownTextProps = {
  text: string;
  streaming?: boolean;
  /** 产物预览：相对图片路径的基准目录 */
  baseDir?: string;
};

function extractText(node: ReactNode): string {
  if (node == null || typeof node === "boolean") return "";
  if (typeof node === "string" || typeof node === "number") return String(node);
  if (Array.isArray(node)) return node.map(extractText).join("");
  if (isValidElement<{ children?: ReactNode }>(node)) {
    return extractText(node.props.children);
  }
  return "";
}

export function MarkdownText({ text, streaming, baseDir }: MarkdownTextProps) {
  const source = normalizeMathDelimiters(text);
  const openLang = streaming ? openFenceLanguage(text) : null;

  return (
    <div className="md">
      <ReactMarkdown
        remarkPlugins={[remarkGfm, remarkMath]}
        rehypePlugins={[
          [rehypeKatex, { throwOnError: false, output: "mathml" }],
          [rehypeHighlight, { detect: false }],
        ]}
        components={{
          pre: ({ children }) => <>{children}</>,
          code: ({ className, children, ...props }) => {
            const match = /language-([\w+-]+)/.exec(className || "");
            const raw = extractText(children).replace(/\n$/, "");
            const isBlock =
              Boolean(match) || (typeof children !== "string" && raw.includes("\n"));
            if (!isBlock) {
              return (
                <code className={className} {...props}>
                  {children}
                </code>
              );
            }
            const lang = (match?.[1] || "text").toLowerCase();
            // 流式全程推迟重型块：出图会撑高气泡，打断贴底滚动。
            const heavy =
              lang === "mermaid" ||
              lang === "markmap" ||
              lang === "html" ||
              lang === "htm";
            const pending =
              Boolean(heavy && streaming) ||
              Boolean(openLang && openLang === lang);
            return (
              <MarkdownCodeBlock language={lang} code={raw} pending={pending}>
                {children}
              </MarkdownCodeBlock>
            );
          },
          img: ({ src, alt }) => (
            <MarkdownImage
              src={typeof src === "string" ? src : undefined}
              alt={alt}
              baseDir={baseDir}
            />
          ),
          a: ({ href, children, ...props }: ComponentPropsWithoutRef<"a">) => (
            <a href={href} target="_blank" rel="noreferrer" {...props}>
              {children}
            </a>
          ),
        }}
      >
        {source}
      </ReactMarkdown>
    </div>
  );
}
