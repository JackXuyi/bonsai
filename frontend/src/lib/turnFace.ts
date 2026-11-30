// W2-T2：回合表情规则映射（plan-presence-im v1 §4.2；不做 LLM 分类）。
import type { DialogueFilter } from "@/lib/types";
import type { FaceState } from "@/lib/types";
import type { ChatMessage } from "@/lib/stores/chatStore";

/** 流式结束后结算本轮消息行表情。 */
export function settleTurnFace(input: {
  proactive?: boolean;
  failure?: { kind?: string } | null;
  filter?: DialogueFilter | null;
  announcementNote?: string | null;
}): FaceState {
  if (input.failure) {
    const kind = input.failure.kind ?? "";
    if (kind === "canceled" || kind === "cancelled" || kind === "interrupted") {
      return "sleepy";
    }
    return "displeased";
  }
  if (input.proactive) return "greeted";
  if (input.filter?.explicit_disagreement) return "focused";
  if (input.filter?.hedged_disagreement) return "displeased";
  if (input.filter?.unconditional_affirmation) return "proud";
  if (input.announcementNote) return "proud";
  return "calm";
}

/** 消息行当前应显示的脸：流式中强制 thinking；否则用结算态或 calm。 */
export function faceForMessage(message: ChatMessage): FaceState {
  if (message.streaming || message.kind === "typing") return "thinking";
  return message.faceState ?? "calm";
}
