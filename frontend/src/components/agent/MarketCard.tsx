"use client";

// 市场发现面卡片：名称 / 简介 / 标签 / 发布者，主操作是安装。
import { Badge } from "@/components/ui/Badge";
import { Button } from "@/components/ui/Button";
import type { MarketMergedItem } from "@/lib/types";

const GRID =
  "m-0 grid list-none grid-cols-1 gap-3 p-0 min-[900px]:grid-cols-2 min-[1200px]:grid-cols-3";

const CARD =
  "flex h-full min-w-0 flex-col gap-2 rounded-[10px] border border-solid border-line bg-card px-3.5 py-3";

const SHIMMER =
  "block rounded-[4px] bg-[linear-gradient(90deg,var(--bg-sunk)_0%,color-mix(in_srgb,var(--card)_70%,var(--bg-sunk))_50%,var(--bg-sunk)_100%)] bg-[length:200%_100%] animate-ui-shimmer motion-reduce:animate-none";

export interface MarketCardProps {
  item: MarketMergedItem;
  busy: boolean;
  onInstall: (item: MarketMergedItem) => void;
}

function riskLabel(item: MarketMergedItem): string | null {
  if (item.kind !== "mcp") return null;
  if (item.risk === "remote") return "外部服务";
  if (item.risk === "ask_write") return "需确认";
  return null;
}

function metaLine(item: MarketMergedItem): string {
  return [item.publisher, item.version].filter(Boolean).join(" · ");
}

export function MarketCard({ item, busy, onInstall }: MarketCardProps) {
  const tags = item.tags.slice(0, 3);
  const risk = riskLabel(item);
  const meta = metaLine(item);
  const titleId = `market-card-${item.id}`;

  return (
    <article className={CARD} data-testid="market-card" aria-labelledby={titleId}>
      <div className="flex items-start justify-between gap-2">
        <h3
          id={titleId}
          className="m-0 min-w-0 flex-1 overflow-hidden text-ellipsis whitespace-nowrap text-[13.5px] font-[650] leading-[1.35] tracking-[-0.01em] text-ink"
        >
          {item.name}
        </h3>
        <Button
          variant="primary"
          size="sm"
          loading={busy}
          onClick={() => onInstall(item)}
        >
          安装
        </Button>
      </div>
      <p className="m-0 min-h-[2.6em] overflow-hidden text-[12px] leading-[1.45] text-muted [display:-webkit-box] [-webkit-box-orient:vertical] [-webkit-line-clamp:2]">
        {item.summary}
      </p>
      {risk || tags.length > 0 ? (
        <div className="flex flex-wrap items-center gap-1">
          {risk ? (
            <Badge tone={item.risk === "remote" ? "warn" : "accent"}>{risk}</Badge>
          ) : null}
          {tags.map((tag) => (
            <Badge key={tag}>{tag}</Badge>
          ))}
        </div>
      ) : null}
      {meta ? (
        <p className="m-0 mt-auto overflow-hidden text-ellipsis whitespace-nowrap text-[11px] leading-[1.45] text-faint">
          {meta}
        </p>
      ) : null}
    </article>
  );
}

export interface MarketCardGridProps {
  items: MarketMergedItem[];
  busyId: string | null;
  onInstall: (item: MarketMergedItem) => void;
}

export function MarketCardGrid({ items, busyId, onInstall }: MarketCardGridProps) {
  return (
    <ul className={GRID} role="list" data-testid="market-grid">
      {items.map((item) => (
        <li key={item.id} className="min-w-0">
          <MarketCard
            item={item}
            busy={busyId === item.id}
            onInstall={onInstall}
          />
        </li>
      ))}
    </ul>
  );
}

export function MarketCardSkeletonGrid() {
  return (
    <div
      className={GRID}
      data-testid="market-grid-skeleton"
      aria-busy="true"
      aria-label="加载中…"
    >
      {Array.from({ length: 6 }, (_, i) => (
        <div key={i} className={CARD} aria-hidden="true">
          <div className="flex items-center justify-between gap-2">
            <span className={`${SHIMMER} h-3.5 w-[46%]`} />
            <span className={`${SHIMMER} h-8 w-14`} />
          </div>
          <span className={`${SHIMMER} h-2.5 w-full`} />
          <span className={`${SHIMMER} h-2.5 w-[78%]`} />
          <span className={`${SHIMMER} mt-auto h-2.5 w-[40%]`} />
        </div>
      ))}
    </div>
  );
}
