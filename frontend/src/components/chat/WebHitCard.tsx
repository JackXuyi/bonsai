"use client";

// 搜索来源卡（plan-chat-structured-display v2）：只读，标题点击走既有外链。
import type { WebHit } from "@/lib/types";
import { webHitHost } from "@/lib/displayBlocks";

export interface WebHitCardProps {
  query: string;
  hits: WebHit[];
}

export function WebHitCard({ query, hits }: WebHitCardProps) {
  return (
    <section
      aria-label={`网页来源：${query || "搜索结果"}`}
      data-testid="web-hit-card"
      className="min-w-0 rounded-[10px] border border-solid border-line-soft bg-bg px-3 py-2"
    >
      <header className="mb-1.5 flex min-w-0 items-center gap-1.5 text-[11px] leading-none text-muted">
        <span className="shrink-0 font-medium">来源</span>
        {query ? (
          <span className="min-w-0 truncate text-faint" title={query}>
            · {query}
          </span>
        ) : null}
        <span className="ml-auto shrink-0 tabular-nums text-faint">
          {hits.length} 条
        </span>
      </header>
      <ol className="m-0 flex list-none flex-col gap-2 p-0">
        {hits.map((hit, i) => {
          const host = webHitHost(hit.url);
          return (
            <li key={`${hit.url}-${i}`} className="min-w-0">
              <a
                href={hit.url}
                target="_blank"
                rel="noreferrer"
                title={hit.url}
                className="block min-w-0 truncate text-[12.5px] font-medium leading-[1.5] text-accent-ink hover:underline focus-visible:underline"
              >
                {hit.title || hit.url}
              </a>
              {hit.snippet ? (
                <p className="m-0 mt-0.5 line-clamp-2 break-words text-[11.5px] leading-[1.5] text-muted">
                  {hit.snippet}
                </p>
              ) : null}
              {host ? (
                <span className="mt-0.5 block truncate text-[10.5px] leading-[1.4] text-faint">
                  {host}
                </span>
              ) : null}
            </li>
          );
        })}
      </ol>
    </section>
  );
}
