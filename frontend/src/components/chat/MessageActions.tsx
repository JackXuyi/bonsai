"use client";

// 气泡底部操作条（spec-s8 S8-c）：时间常驻灰字，复制 / 编辑 / 查看详情 hover 浮现。
// 「查看详情」跳 /trace/[turnId]；历史气泡只带 eventId 时点击反查（旧消息
// 查不到 → toast 说明，而不是预知性的隐藏入口）。
import { useCallback } from "react";
import { useRouter } from "next/navigation";
import { turnTraceFindByEvent } from "@/lib/commands";
import { inTauri } from "@/lib/tauriInvoke";
import { formatWhen } from "@/lib/format";
import { toast } from "@/lib/stores/uiStore";
import type { ChatMessage } from "@/lib/stores/chatStore";
import { msgAct, msgActTrace, msgActions, msgTime } from "./bubbleClasses";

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
      <button type="button" className={msgAct} onClick={copy}>
        复制
      </button>
      {onEdit ? (
        <button type="button" className={msgAct} onClick={onEdit}>
          编辑
        </button>
      ) : null}
      {onRegenerate ? (
        <button
          type="button"
          className={msgAct}
          onClick={() => onRegenerate(message.id)}
        >
          换个说法
        </button>
      ) : null}
      {canTrace && (
        <button type="button" className={msgActTrace} onClick={openTrace}>
          查看详情 →
        </button>
      )}
    </div>
  );
}
