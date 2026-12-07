"use client";

import { useEffect, useState, type ReactNode } from "react";
import { MermaidBlock } from "./MermaidBlock";
import { MarkmapBlock } from "./MarkmapBlock";
import { HtmlPreviewFrame } from "./HtmlPreviewFrame";
import { cn } from "@/lib/cn";

export type MarkdownCodeBlockProps = {
  language: string;
  code: string;
  /** 流式且该语言围栏未闭合 */
  pending?: boolean;
  children?: ReactNode;
};

export function MarkdownCodeBlock({
  language,
  code,
  pending,
  children,
}: MarkdownCodeBlockProps) {
  const lang = language.toLowerCase();
  if (lang === "mermaid") {
    return <MermaidBlock source={code} pending={pending} />;
  }
  if (lang === "markmap") {
    return <MarkmapBlock source={code} pending={pending} />;
  }
  if (lang === "html" || lang === "htm") {
    return <HtmlPreviewFrame source={code} pending={pending} />;
  }
  return (
    <PlainCodeBlock language={lang || "text"} code={code}>
      {children}
    </PlainCodeBlock>
  );
}

function PlainCodeBlock({
  language,
  code,
  children,
}: {
  language: string;
  code: string;
  children?: ReactNode;
}) {
  const [copied, setCopied] = useState(false);
  useEffect(() => {
    if (!copied) return;
    const t = window.setTimeout(() => setCopied(false), 1500);
    return () => window.clearTimeout(t);
  }, [copied]);

  return (
    <div
      className="my-2 overflow-hidden rounded-[10px] border border-solid border-line bg-bg-sunk"
      data-testid="md-code-block"
    >
      <div className="flex items-center gap-2 border-0 border-b border-solid border-line-soft px-2.5 py-1">
        <span className="mr-auto text-[10.5px] text-muted">{language}</span>
        <button
          type="button"
          className={cn(
            "m-0 cursor-pointer rounded-[6px] border border-solid border-line bg-transparent px-1.5 py-0.5 font-[inherit] text-[10.5px] text-muted",
            "hover:border-accent hover:text-accent-ink"
          )}
          onClick={() => {
            void navigator.clipboard.writeText(code).then(() => setCopied(true));
          }}
        >
          {copied ? "已复制" : "复制"}
        </button>
      </div>
      <pre className="m-0 overflow-x-auto px-3 py-2.5 text-[12px] leading-relaxed">
        <code className={`language-${language} hljs`}>{children ?? code}</code>
      </pre>
    </div>
  );
}
