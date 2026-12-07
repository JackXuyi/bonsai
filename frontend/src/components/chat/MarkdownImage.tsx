"use client";

import { useEffect, useState } from "react";
import { useEscapeKey } from "@/hooks/useEscapeKey";
import { cn } from "@/lib/cn";
import { loadMediaSrc, mediaErrText } from "@/lib/mediaUrl";

export type MarkdownImageProps = {
  src?: string;
  alt?: string;
  baseDir?: string;
};

export function MarkdownImage({ src, alt, baseDir }: MarkdownImageProps) {
  const [url, setUrl] = useState<string | null>(null);
  const [error, setError] = useState<string | null>(null);
  const [loading, setLoading] = useState(true);
  const [fullscreen, setFullscreen] = useState(false);

  useEscapeKey(fullscreen, () => setFullscreen(false));

  useEffect(() => {
    if (!src) {
      setLoading(false);
      setError("缺少图片地址");
      return;
    }
    let cancelled = false;
    setLoading(true);
    setError(null);
    void loadMediaSrc(src, baseDir)
      .then((u) => {
        if (cancelled) return;
        setUrl(u);
        setLoading(false);
      })
      .catch((e) => {
        if (cancelled) return;
        setError(mediaErrText(e));
        setUrl(null);
        setLoading(false);
      });
    return () => {
      cancelled = true;
    };
  }, [src, baseDir]);

  if (loading) {
    return (
      <span
        className="my-1.5 block min-h-[48px] rounded-[8px] bg-bg-sunk px-2 py-3 text-[11.5px] text-muted"
        data-testid="md-image-loading"
      >
        加载图片…
      </span>
    );
  }

  if (error || !url) {
    return (
      <span
        className="my-1.5 block rounded-[8px] border border-solid border-line bg-bg-sunk px-2 py-1.5 text-[11.5px] text-muted"
        data-testid="md-image-error"
      >
        {error ?? "图片加载失败"}
        {src ? (
          <>
            {" · "}
            <a
              href={/^https?:/i.test(src) ? src : undefined}
              className="text-accent-ink underline"
              target="_blank"
              rel="noreferrer"
              onClick={(e) => {
                if (!/^https?:/i.test(src)) e.preventDefault();
              }}
            >
              {src}
            </a>
          </>
        ) : null}
      </span>
    );
  }

  return (
    <>
      <button
        type="button"
        className="my-1.5 block max-w-full cursor-zoom-in border-0 bg-transparent p-0"
        onClick={() => setFullscreen(true)}
        aria-label={alt ? `查看大图：${alt}` : "查看大图"}
      >
        {/* eslint-disable-next-line @next/next/no-img-element */}
        <img
          src={url}
          alt={alt ?? ""}
          className="max-h-[360px] max-w-full rounded-[8px] object-contain"
          data-testid="md-image"
        />
      </button>
      {fullscreen ? (
        <div
          className="fixed inset-0 z-[80] flex items-center justify-center bg-[color-mix(in_srgb,var(--ink)_45%,transparent)] p-4"
          role="dialog"
          aria-modal="true"
          aria-label="图片全屏"
          onClick={() => setFullscreen(false)}
        >
          {/* eslint-disable-next-line @next/next/no-img-element */}
          <img
            src={url}
            alt={alt ?? ""}
            className={cn(
              "max-h-[min(92vh,900px)] max-w-full object-contain",
              "rounded-[8px] bg-card shadow-2"
            )}
            onClick={(e) => e.stopPropagation()}
          />
        </div>
      ) : null}
    </>
  );
}
