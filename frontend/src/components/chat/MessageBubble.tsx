"use client";

// 单条消息气泡：按回合包裹，对齐气泡与操作条间距。
import type { ChatMessage } from "@/lib/stores/chatStore";
import { PredictionCard } from "./PredictionCard";
import { ReminderBubble } from "./ReminderBubble";
import { PlanInlineBubble } from "./PlanInlineBubble";
import { MessageActions } from "./MessageActions";
import { MarkdownText } from "./MarkdownText";

export function MessageBubble({
  message,
  onStick,
  onRetry,
}: {
  message: ChatMessage;
  onStick?: () => void;
  /** 失败行「重试」（plan-retry T7）：仅 retryable 时出现 */
  onRetry?: (botMessageId: number) => void;
}) {
  if (message.kind === "typing") {
    return (
      <div className="msg-turn bot">
        <div className="bubble bot typing" aria-label="正在输入">
          <i />
          <i />
          <i />
        </div>
      </div>
    );
  }

  if (message.kind === "prediction") {
    return (
      <div className="msg-turn bot">
        <div className="bubble bot prediction">
          <span className="body">{message.prediction?.guess ?? message.text}</span>
          <br />
          <PredictionCard id={message.prediction!.id} onStick={onStick} />
        </div>
      </div>
    );
  }

  if (message.kind === "reminder") {
    return (
      <div className="msg-turn bot">
        <ReminderBubble message={message} onStick={onStick} />
      </div>
    );
  }

  if (message.kind === "plan" && message.planTaskId) {
    return (
      <div className="msg-turn bot">
        <PlanInlineBubble planTaskId={message.planTaskId} />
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

  return (
    <div className={`msg-turn ${isUser ? "user" : "bot"}`}>
      <div className={`bubble ${isUser ? "user" : "bot"}${variant ? " " + variant : ""}`}>
        {isUser ? <span className="body">{message.text}</span> : <MarkdownText text={message.text} />}
        {isUser && message.pinnedSkills && message.pinnedSkills.length > 0 ? (
          <span className="bubble-pins" aria-label="本轮技能">
            {message.pinnedSkills.map((p) => (
              <span key={p.id} className="bubble-pin">
                {p.name}
              </span>
            ))}
          </span>
        ) : null}
        {message.streaming && <span className="caret" />}
        {message.note ? (
          <>
            <br />
            <span className="badge">{message.note}</span>
          </>
        ) : null}
      </div>
      {message.failure && !message.streaming ? (
        <div className="turn-failure" role="status">
          <span className="turn-failure-text">
            这一轮没等到结果：{message.failure.message}
          </span>
          {message.failure.retryable && onRetry ? (
            <button
              type="button"
              className="turn-failure-retry"
              onClick={() => onRetry(message.id)}
            >
              重试
            </button>
          ) : null}
        </div>
      ) : null}
      {!message.streaming && <MessageActions message={message} />}
    </div>
  );
}
