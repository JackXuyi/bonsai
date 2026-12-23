"use client";

// 结构化展示块（plan-chat-structured-display v2）：正文下方；空则不留占位。
// 流式中不渲染——调用方（MessageBubble）在 !streaming 时才挂。
import type { DisplayBlock } from "@/lib/types";
import { AgendaCard } from "./AgendaCard";
import { WebHitCard } from "./WebHitCard";

export interface DisplayBlocksProps {
  blocks?: DisplayBlock[] | null;
}

export function DisplayBlocks({ blocks }: DisplayBlocksProps) {
  if (!blocks?.length) return null;
  return (
    <div
      data-testid="display-blocks"
      aria-label="相关结果卡片"
      role="group"
      className="mt-2 flex min-w-0 flex-col gap-2"
    >
      {blocks.map((block, i) => {
        switch (block.kind) {
          case "web_hits":
            return (
              <WebHitCard key={`web-${i}`} query={block.query} hits={block.hits} />
            );
          case "calendar_agenda":
            return (
              <AgendaCard
                key={`agenda-${i}`}
                label={block.day === "tomorrow" ? "明天" : "今天"}
                items={block.items}
              />
            );
          case "calendar_search":
            return (
              <AgendaCard
                key={`search-${i}`}
                label={block.query ? `「${block.query}」` : "搜索结果"}
                items={block.items}
              />
            );
          case "calendar_next":
            return block.item ? (
              <AgendaCard key={`next-${i}`} label="下一场" items={[block.item]} />
            ) : null;
          default:
            return null;
        }
      })}
    </div>
  );
}
