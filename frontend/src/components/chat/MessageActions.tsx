"use client";

// 气泡底部操作条（spec-s8 S8-c）：时间常驻灰字；复制 / 编辑 / 换个说法 / 详情
// 以图标 + aria-label 呈现，细指针设备 hover 延迟浮现（触屏常显）。
import { useCallback } from "react";
import { useRouter } from "next/navigation";
import { turnTraceFindByEvent } from "@/lib/commands";
import { inTauri } from "@/lib/tauriInvoke";
import { formatWhen } from "@/lib/format";
import { toast } from "@/lib/stores/uiStore";
import type { ChatMessage } from "@/lib/stores/chatStore";
import { msgAct, msgActSvg, msgActions, msgTime } from "./bubbleClasses";

function ActIcon({
  children,
  label,
  onClick,
}: {
  children: React.ReactNode;
  label: string;
  onClick: () => void;
}) {
  return (
    <button
      type="button"
      className={msgAct}
      aria-label={label}
      title={label}
      onClick={onClick}
    >
      <svg viewBox="0 0 24 24" aria-hidden="true" className={msgActSvg}>
        {children}
      </svg>
    </button>
  );
}

export function MessageActions({
  message,
  onRegenerate,
  onEdit,
}: {
  message: ChatMessage;
  /** W1-T9：换个说法（每轮一次） */
  onRegenerate?: (botMessageId: number) => void;
  /** 用户消息重新编辑（进入行内编辑态） */
  onEdit?: () => void;
}) {
  const router = useRouter();
  const canTrace = Boolean(message.turnId || message.eventId);

  const copy = useCallback(() => {
    const ok = () => toast("已复制");
    const fail = () => toast("复制失败");
    if (navigator.clipboard) {
      navigator.clipboard.writeText(message.text).then(ok, fail);
    } else {
      fail();
    }
  }, [message.text]);

  const openTrace = useCallback(() => {
    if (message.turnId) {
      // 静态导出（output: export）不支持动态路由段，trace 入口统一走 query
      router.push(`/trace?turn=${message.turnId}`);
      return;
    }
    if (!inTauri || !message.eventId) return;
    void turnTraceFindByEvent(message.eventId)
      .then((tid) => {
        if (tid) router.push(`/trace?turn=${tid}`);
        else toast("这条消息产生于链路追踪上线前，没有留下记录");
      })
      .catch(() => toast("查不到追踪记录"));
  }, [message.turnId, message.eventId, router]);

  return (
    <div className={msgActions(message.kind === "user")}>
      {message.ts && <span className={msgTime}>{formatWhen(message.ts)}</span>}
      <ActIcon label="复制" onClick={copy}>
        <rect x="9" y="9" width="13" height="13" rx="2" />
        <path d="M5 15V5a2 2 0 0 1 2-2h10" />
      </ActIcon>
      {onEdit ? (
        <ActIcon label="编辑" onClick={onEdit}>
          <path d="M12 20h9" />
          <path d="M16.5 3.5a2.1 2.1 0 0 1 3 3L7 19l-4 1 1-4Z" />
        </ActIcon>
      ) : null}
      {onRegenerate ? (
        <ActIcon label="换个说法" onClick={() => onRegenerate(message.id)}>
          <polyline points="1 4 1 10 7 10" />
          <path d="M3.5 15a9 9 0 1 0 .7-5.3L1 10" />
        </ActIcon>
      ) : null}
      {canTrace && (
        <ActIcon label="查看详情" onClick={openTrace}>
          <circle cx="12" cy="12" r="10" />
          <line x1="12" y1="16" x2="12" y2="12" />
          <line x1="12" y1="8" x2="12.01" y2="8" />
        </ActIcon>
      )}
    </div>
  );
}
