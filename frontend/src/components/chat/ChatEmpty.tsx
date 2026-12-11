"use client";

// 对话空态：陪伴者形象、一句现状、三条可直接发送的开场。
import { EmptyStateFace } from "@/components/chat/EmptyStateFace";
import { cn } from "@/lib/cn";

const STARTER_PROMPTS = [
  "在忙什么？",
  "帮我记一下今天的事",
  "帮我理一理手头的事",
];

function starterRow(divided: boolean): string {
  return cn(
    "flex min-h-touch w-full cursor-pointer select-none items-center border-0 bg-transparent px-s4 py-s2 text-left font-[inherit] text-md text-ink transition-colors duration-[160ms] ease-[ease] hover:bg-accent-wash hover:text-accent-ink focus-visible:outline-none focus-visible:shadow-[inset_0_0_0_2px_var(--accent)] motion-reduce:transition-none",
    divided && "border-t border-solid border-line-soft",
  );
}

export interface ChatEmptyProps {
  onStart: (prompt: string) => void;
}

export function ChatEmpty({ onStart }: ChatEmptyProps) {
  return (
    <div className="empty mx-auto flex w-full max-w-sm flex-col items-center py-s6 text-center animate-fade-in-slow motion-reduce:animate-none">
      <EmptyStateFace />
      <p className="mt-s4 text-md font-semibold text-ink">还没聊过</p>
      <p className="mt-s2 max-w-[24ch] text-pretty text-sm text-muted">
        从一句小事开始就好。
      </p>
      <div className="mt-s5 w-full overflow-hidden rounded-[18px] border border-solid border-line bg-card text-left">
        {STARTER_PROMPTS.map((prompt, index) => (
          <button
            key={prompt}
            type="button"
            className={starterRow(index > 0)}
            onClick={() => onStart(prompt)}
          >
            {prompt}
          </button>
        ))}
      </div>
    </div>
  );
}
