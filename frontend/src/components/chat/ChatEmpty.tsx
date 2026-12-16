"use client";

// 对话空态：陪伴者形象、一句现状、三条可直接发送的开场（松散 pill，无整卡容器）。
import { EmptyStateFace } from "@/components/chat/EmptyStateFace";
import { cn } from "@/lib/cn";
import { useLlmStore } from "@/lib/stores/llmStore";

const STARTER_PROMPTS = [
  "在忙什么？",
  "帮我记一下今天的事",
  "帮我理一理手头的事",
];

const starterChip = cn(
  "flex min-h-touch w-full cursor-pointer select-none items-center justify-center rounded-pill border border-solid border-line bg-transparent px-s4 py-s2 text-center font-[inherit] text-md text-ink transition-[color,background,border-color] duration-[160ms] ease-[ease]",
  "hover:border-accent hover:bg-accent-wash hover:text-accent-ink",
  "focus-visible:outline-none focus-visible:shadow-focus",
  "motion-reduce:transition-none",
);

export interface ChatEmptyProps {
  onStart: (prompt: string) => void;
}

export function ChatEmpty({ onStart }: ChatEmptyProps) {
  const hasCloud = useLlmStore((s) => (s.cloudEntries?.length ?? 0) > 0);
  const tip = hasCloud
    ? "试试：帮我约明天下午开会"
    : "先添加云端模型再办事";

  return (
    <div className="empty mx-auto flex w-full max-w-sm flex-col items-center py-s6 text-center">
      <EmptyStateFace />
      <p className="mt-s4 text-md font-semibold text-ink">还没聊过</p>
      <p className="mt-s2 max-w-[24ch] text-pretty text-sm text-muted">
        从一句小事开始就好。
      </p>
      <p className="mt-s2 max-w-[28ch] text-pretty text-xs text-muted" data-testid="empty-do-tip">
        {tip}
      </p>
      <div className="mt-s5 flex w-full flex-col gap-s2" role="group" aria-label="开场">
        {STARTER_PROMPTS.map((prompt) => (
          <button
            key={prompt}
            type="button"
            className={starterChip}
            onClick={() => onStart(prompt)}
          >
            {prompt}
          </button>
        ))}
      </div>
    </div>
  );
}
