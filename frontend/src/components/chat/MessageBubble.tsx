"use client";

// 单条消息气泡：按回合包裹；助手行挂 AssistantPresence（W2）。
import { useRouter } from "next/navigation";
import { useState } from "react";
import { useChatStore, type ChatMessage } from "@/lib/stores/chatStore";
import { useSessionStore } from "@/lib/stores/sessionStore";
import {
  CTA_SWITCH_CLOUD_DO,
} from "@/lib/sessionPolicy";
import {
  cloudSettingsHref,
  switchCloudAndDo,
} from "@/lib/switchCloudDo";
import { PredictionCard } from "./PredictionCard";
import { ReminderBubble } from "./ReminderBubble";
import { PlanInlineBubble } from "./PlanInlineBubble";
import { ArtifactBar } from "./ArtifactBar";
import { MessageActions } from "./MessageActions";
import { UserBubbleEdit } from "./UserBubbleEdit";
import { MarkdownText } from "./MarkdownText";
import { StanceMark, stanceKindFromFilter } from "./StanceMark";
import { DisplayBlocks } from "./DisplayBlocks";
import { AssistantPresence } from "./AssistantPresence";
import { ProactiveShutUp } from "./ProactiveShutUp";
import { DeliveryReport } from "./DeliveryReport";
import { faceForMessage } from "@/lib/turnFace";
import { ToolTurnDetails } from "@/components/chat/ToolTurnDetails";
import {
  bubbleBot,
  bubblePin,
  bubblePins,
  bubbleBadge,
  bubbleUser,
  caret,
  msgTurn,
  turnFailure,
  turnFailureRetry,
  turnFailureText,
  typingDot,
  typingLabel,
} from "./bubbleClasses";

export function MessageBubble({
  message,
  onStick,
  onRetry,
  onRegenerate,
  onEditResend,
  chatBusy,
}: {
  message: ChatMessage;
  onStick?: () => void;
  /** 失败行「重试」（plan-retry T7）：仅 retryable 时出现 */
  onRetry?: (botMessageId: number) => void;
  /** W1-T9：立场命中后换个说法 */
  onRegenerate?: (botMessageId: number) => void;
  /** 用户消息重新编辑并重发 */
  onEditResend?: (userMessageId: number, text: string) => void | Promise<void>;
  /** 回合进行中禁用编辑入口 */
  chatBusy?: boolean;
}) {
  const [editing, setEditing] = useState(false);
  const [ctaBusy, setCtaBusy] = useState(false);
  const router = useRouter();
  const sessionId = useSessionStore((s) => s.currentId);

  async function onSwitchCloudDo() {
    if (ctaBusy) return;
    setCtaBusy(true);
    try {
      const r = await switchCloudAndDo(sessionId);
      if (!r.ok && r.reason === "no_cloud") {
        router.push(cloudSettingsHref());
      }
    } finally {
      setCtaBusy(false);
    }
  }

  if (message.kind === "typing") {
    return (
      <div className={msgTurn("bot")}>
        <AssistantPresence faceState="thinking">
          <div className={bubbleBot("typing")} aria-label="正在想">
            <i className={typingDot} />
            <i className={typingDot} />
            <i className={typingDot} />
            <span className={typingLabel}>正在想</span>
          </div>
        </AssistantPresence>
      </div>
    );
  }

  if (message.kind === "prediction") {
    return (
      <div className={msgTurn("bot")}>
        <AssistantPresence faceState={faceForMessage(message)}>
          <div className={bubbleBot("prediction")}>
            <span className="body">{message.prediction?.guess ?? message.text}</span>
            <br />
            <PredictionCard id={message.prediction!.id} onStick={onStick} />
          </div>
        </AssistantPresence>
      </div>
    );
  }

  if (message.kind === "reminder") {
    return (
      <div className={msgTurn("bot")}>
        <AssistantPresence faceState={message.faceState ?? "greeted"}>
          <ReminderBubble message={message} onStick={onStick} />
        </AssistantPresence>
      </div>
    );
  }

  if (message.kind === "plan" && message.planTaskId) {
    return (
      <div className={msgTurn("bot")}>
        <AssistantPresence faceState={message.faceState ?? "focused"}>
          <PlanInlineBubble planTaskId={message.planTaskId} />
        </AssistantPresence>
      </div>
    );
  }

  if (message.kind === "artifacts" && message.artifactTaskId) {
    return (
      <div className={msgTurn("bot")}>
        <ArtifactBar taskId={message.artifactTaskId} />
      </div>
    );
  }

  const isUser = message.kind === "user";
  const variant =
    message.kind === "announcement"
      ? "prediction"
      : message.proactive
        ? "proactive"
        : "";

  if (isUser && editing && onEditResend) {
    return (
      <div className={msgTurn("user")}>
        <UserBubbleEdit
          initialText={message.text}
          pinnedSkills={message.pinnedSkills}
          busy={chatBusy}
          onCancel={() => setEditing(false)}
          onSubmit={(text) => {
            setEditing(false);
            void onEditResend(message.id, text);
          }}
        />
      </div>
    );
  }

  const bubble = (
    <>
      <div className={isUser ? bubbleUser() : bubbleBot(variant || undefined)}>
        {isUser ? (
          <span className="body">{message.text}</span>
        ) : (
          <MarkdownText text={message.text} streaming={Boolean(message.streaming)} />
        )}
        {isUser && message.pinnedSkills && message.pinnedSkills.length > 0 ? (
          <span className={bubblePins} aria-label="本轮技能">
            {message.pinnedSkills.map((p) => (
              <span key={p.id} className={bubblePin}>
                {p.name}
              </span>
            ))}
          </span>
        ) : null}
        {message.streaming && <span className={caret} />}
        {!isUser && !message.streaming && message.filter ? (
          <>
            <br />
            <StanceMark filter={message.filter} />
          </>
        ) : null}
        {!isUser && !message.streaming ? (
          <DisplayBlocks blocks={message.blocks} />
        ) : null}
        {message.note ? (
          <>
            <br />
            <span className={bubbleBadge}>{message.note}</span>
          </>
        ) : null}
        {!isUser && !message.streaming ? (
          <ToolTurnDetails turnId={message.turnId} note={message.note} />
        ) : null}
        {!isUser &&
        message.proactive &&
        !message.streaming &&
        message.kind === "bot" ? (
          <ProactiveShutUp onStick={onStick} />
        ) : null}
      </div>
      {message.failure && !message.streaming ? (
        <div className={turnFailure} role="status">
          <span className={turnFailureText}>
            这一轮没等到结果：{message.failure.message}
          </span>
          {message.failure.retryable && onRetry ? (
            <button
              type="button"
              className={turnFailureRetry}
              onClick={() => onRetry(message.id)}
            >
              重试
            </button>
          ) : null}
        </div>
      ) : null}
      {!isUser &&
      !message.streaming &&
      message.cta === CTA_SWITCH_CLOUD_DO ? (
        <div className={turnFailure} role="group" aria-label="切换办事模式">
          <button
            type="button"
            className={turnFailureRetry}
            disabled={ctaBusy || chatBusy}
            title="切换云端并设为做"
            aria-label="切换云端并设为做"
            onClick={() => void onSwitchCloudDo()}
          >
            切换云端并设为做
          </button>
        </div>
      ) : null}
      {!isUser && !message.streaming && message.delivery?.length ? (
        <DeliveryReport items={message.delivery} />
      ) : null}
      {!message.streaming && (
        <MessageActions
          message={message}
          onRegenerate={canOfferRegenerate(message) ? onRegenerate : undefined}
          onEdit={
            isUser && onEditResend && !chatBusy
              ? () => setEditing(true)
              : undefined
          }
        />
      )}
    </>
  );

  if (isUser) {
    return <div className={msgTurn("user")}>{bubble}</div>;
  }

  return (
    <div className={msgTurn("bot")}>
      <AssistantPresence faceState={faceForMessage(message)}>{bubble}</AssistantPresence>
    </div>
  );
}

/** 缓冲/顺着说标记 + 本轮用户尚未用过换个说法。 */
function canOfferRegenerate(message: ChatMessage): boolean {
  if (message.kind !== "bot") return false;
  const f = message.filter;
  if (!f?.unconditional_affirmation && !f?.hedged_disagreement) return false;
  if (!stanceKindFromFilter(f)) return false;
  const msgs = useChatStore.getState().messages;
  const idx = msgs.findIndex((m) => m.id === message.id);
  if (idx < 0) return false;
  for (let i = idx - 1; i >= 0; i--) {
    if (msgs[i].kind === "user") return !msgs[i].regenUsed;
  }
  return false;
}
