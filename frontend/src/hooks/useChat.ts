"use client";

// 发送 + 事件驱动的流式接收（2026-11-23 重构，P1）。
// 后端 `dialogue_chat_stream` 现在是 **fire-and-forget**：命令立即返回，整轮
// 结果通过同一 Channel 的 `turn_done` / `turn_error` 事件回传。这样一轮真的
// 跑几分钟也不会被 IPC 兜底超时误判（旧实现是「命令整轮才 resolve」）。
// 兜底改为**事件静默看门狗**：超过 IDLE_TIMEOUT_MS 没有任何事件才算断。
// task_* → planStore；planned 任务另插 kind=plan 气泡（plan-chat-agent-inline）。
import { useCallback } from "react";
import { Channel } from "@tauri-apps/api/core";
import {
  artifactListTask,
  dialogueCancel,
  dialogueChatStream,
  dialogueRewind,
  facePreview,
} from "@/lib/commands";
import { inTauri } from "@/lib/tauriInvoke";
import { noteFor } from "@/components/face/frames";
import { useChatStore } from "@/lib/stores/chatStore";
import { useLlmStore } from "@/lib/stores/llmStore";
import { usePlanStore } from "@/lib/stores/planStore";
import { useSessionStore } from "@/lib/stores/sessionStore";
import { useSessionStatsStore } from "@/lib/stores/useSessionStatsStore";
import { toast } from "@/lib/stores/uiStore";
import type {
  DialogueFilter,
  DialogueOutcome,
  DisplayBlock,
  FaceState,
  SessionStats,
  TurnFailure,
} from "@/lib/types";
import type { ComposerSendMeta } from "@/components/chat/Composer";
import { settleTurnFace } from "@/lib/turnFace";

/** 事件静默上限：模型层重试（plan-retry §4.2）把最长静默拉到
 *  3 次 × 120s ≈ 360s；240s 是折中——覆盖「一次超时 + 一次重试」的常见
 *  形状，又不至于让真断流的等待变得不可忍受。只判「真断了」，不判「慢」。 */
export const IDLE_TIMEOUT_MS = 240000;

/** 旧兜底句标记：取长规则用——本地已流出的字不许被它盖掉（plan-retry §7.2）。 */
const FALLBACK_MARK = "脑子转不动";

type StreamMsg = {
  delta?: string;
  task_step?: unknown;
  /** plan-session-stats P1：进行中提示；权威仍 turn_done hydrate */
  stats_tick?: SessionStats;
  turn_done?: DialogueOutcome;
  /** T7：对象优先；旧字符串仍兼容。 */
  turn_error?: string | TurnFailure;
};

function turnErrorText(err: string | TurnFailure): string {
  return typeof err === "string" ? err : err.message;
}

function turnErrorFailure(err: string | TurnFailure): TurnFailure {
  if (typeof err === "string") {
    return { kind: "internal", message: err, retryable: true };
  }
  return err;
}

/** 正文取长：已流出的字只增不减；兜底句不得覆盖流式正文。 */
export function pickReplyText(local: string, outcomeReply: string): string {
  if (local.trim() && outcomeReply.includes(FALLBACK_MARK)) return local;
  return local.length > outcomeReply.length ? local : outcomeReply;
}

export function useChat() {
  const chatting = useChatStore((s) => s.chatting);
  const chat = useChatStore;

  /** 叫停本轮：后端取消标志置位，循环会在下一步边界收尾（T4）。 */
  const cancel = useCallback(async () => {
    const taskId = chat.getState().activeTaskId;
    if (!taskId) {
      toast("还没开始执行，等它动起来再叫停");
      return;
    }
    try {
      await dialogueCancel(taskId);
      toast("已叫停");
    } catch {
      toast("叫停没生效，再看看日志");
    }
  }, [chat]);

  /** 开一轮流：`reuseUserId` 有值时不插新 user 气泡（失败重试）。 */
  const beginTurn = useCallback(
    (
      text: string,
      reuseUserId: number | null,
      pinnedSkills?: { id: string; name: string }[]
    ) => {
    const pins = pinnedSkills ?? [];
    if (chat.getState().chatting) return;
    if (!text.trim() && pins.length === 0) return;

    // Q2：本地 + skill pin → 阻止（技能只在云端注入）。
    if (pins.length > 0 && useLlmStore.getState().provider !== "cloud") {
      toast("技能仅在云端模式可用，请先切换到云端模型");
      return;
    }

    const store = chat.getState();
    if (!inTauri) {
      if (reuseUserId === null) {
        store.add({
          kind: "user",
          text,
          pinnedSkills: pins.length ? pins : undefined,
        });
      }
      store.add({
        kind: "bot",
        text: "（浏览器预览模式：Rust 后端未连接，发消息不会有人回。）",
      });
      return;
    }

    const userId =
      reuseUserId ??
      store.add({
        kind: "user",
        text,
        ts: new Date().toISOString(),
        pinnedSkills: pins.length ? pins : undefined,
      });
    const sessionId = useSessionStore.getState().currentId;
    if (!store.beginChat()) return;
    let typingId = store.add({ kind: "typing", text: "" });
    const pinnedIds = pins.map((p) => p.id);

    const plan = usePlanStore.getState();
    let bubbleId: number | null = null;
    let settled = false;
    let idle: ReturnType<typeof setTimeout> | undefined;

    const clearTyping = () => {
      store.remove(typingId);
    };

    const endTurn = () => {
      store.endChat();
      if (idle) clearTimeout(idle);
      idle = undefined;
      // 一轮写完后会话标题/排序会变，顺手刷新托盘菜单（此时菜单未打开）。
      void useSessionStore.getState().load();
    };

    // 失败/断流：已流出的字一个都不撤（后端可能仍在跑，撤了就前后端各说一套）。
    // 读 messages 必须用 chat.getState() 新快照——beginTurn 开头缓存的
    // store.messages 在 appendText 之后是过期的。
    const fail = (reason: string | TurnFailure) => {
      clearTyping();
      const f = turnErrorFailure(reason);
      const msg = turnErrorText(reason);
      if (bubbleId !== null) {
        const local =
          chat.getState().messages.find((m) => m.id === bubbleId)?.text ?? "";
        store.patch(bubbleId, {
          streaming: false,
          failure: f,
          faceState: settleTurnFace({ failure: f }),
          // 无本地正文时用 hint 填；有正文只挂 failure，不覆盖。
          ...(local.trim() ? {} : { text: msg }),
        });
      } else {
        store.add({
          kind: "bot",
          text: msg,
          failure: f,
          faceState: settleTurnFace({ failure: f }),
        });
      }
    };

    const armIdle = () => {
      if (idle) clearTimeout(idle);
      idle = setTimeout(() => {
        if (settled) return;
        settled = true;
        fail({
          kind: "timeout",
          message: `静默超过 ${IDLE_TIMEOUT_MS / 1000} 秒`,
          retryable: true,
        });
        endTurn();
        toast("等太久了：它可能还在后台跑");
      }, IDLE_TIMEOUT_MS);
    };

    const onDelta = new Channel<StreamMsg>();
    onDelta.onmessage = (msg) => {
      if (settled) return;
      armIdle();

      if (msg?.task_step) {
        const ev = msg.task_step as {
          event?: string;
          id?: string;
          planned?: boolean;
          goal?: string;
        };
        if (ev?.event === "task_start" && typeof ev.id === "string") {
          store.setActiveTaskId(ev.id);
          if (ev.planned) {
            const snap = chat.getState().messages;
            const existing = snap.find(
              (m) => m.kind === "plan" && m.planTaskId === ev.id,
            );
            if (!existing) {
              // 插在 typing 之前，避免计划卡跑到流式气泡后面
              clearTyping();
              store.add({
                kind: "plan",
                text: ev.goal ?? "",
                planTaskId: ev.id,
              });
              typingId = store.add({ kind: "typing", text: "" });
            }
          }
        }
        plan.applyTaskEvent(msg.task_step);
        if (
          ev?.event === "task_start" ||
          ev?.event === "task_done" ||
          ev?.event === "task_canceled"
        ) {
          void plan.refresh();
        }
        // M2：写成功后插产物条（只投影，无正文）；会话已切走则丢弃。
        if (ev?.event === "task_done" && typeof ev.id === "string") {
          const tid = ev.id;
          void artifactListTask(tid)
            .then((rows) => {
              if (!rows.length) return;
              if (useSessionStore.getState().currentId !== sessionId) return;
              const snap = chat.getState().messages;
              if (
                snap.some(
                  (m) => m.kind === "artifacts" && m.artifactTaskId === tid,
                )
              ) {
                return;
              }
              store.add({
                kind: "artifacts",
                text: "",
                artifactTaskId: tid,
              });
            })
            .catch(() => {});
        }
        return;
      }

      if (msg?.stats_tick) {
        useSessionStatsStore.getState().applyTick(sessionId, msg.stats_tick);
        return;
      }

      if (useSessionStore.getState().currentId !== sessionId) {
        if (msg?.turn_done || msg?.turn_error) {
          settled = true;
          endTurn();
        }
        return;
      }

      if (msg?.turn_done) {
        settled = true;
        const outcome = msg.turn_done;
        if (bubbleId === null) {
          clearTyping();
          bubbleId = store.add({
            kind: "bot",
            text: "",
            ts: new Date().toISOString(),
          });
        } else {
          clearTyping();
        }
        const local =
          chat.getState().messages.find((m) => m.id === bubbleId)?.text ?? "";
        const body = pickReplyText(local, outcome.reply);
        store.setText(bubbleId, body);
        // 失败行已经说清原因，徽注不再叠「本地模型未就绪」。
        store.setNote(bubbleId, outcome.failure ? "" : noteFor(outcome));
        const patch: {
          turnId?: number;
          failure?: TurnFailure;
          filter?: DialogueFilter;
          faceState?: FaceState;
          cta?: string;
          delivery?: { tool: string; line: string }[];
          blocks?: DisplayBlock[];
        } = {};
        if (outcome.turn_id) {
          patch.turnId = outcome.turn_id;
          store.patch(userId, { turnId: outcome.turn_id });
        }
        if (outcome.failure) {
          patch.failure = outcome.failure;
        }
        // W1-T2：FilterReport 随 turn_done 落到气泡，供 StanceMark。
        if (outcome.filter) {
          patch.filter = outcome.filter;
        }
        if (outcome.cta) {
          patch.cta = outcome.cta;
        }
        if (outcome.delivery?.length) {
          patch.delivery = outcome.delivery;
        }
        if (outcome.blocks?.length) {
          patch.blocks = outcome.blocks;
        }
        // W2-T2：本轮表情结算（规则映射；同步顶栏/ChatPet）。
        const faceSettled = settleTurnFace({
          proactive: false,
          failure: outcome.failure,
          filter: outcome.filter,
        });
        patch.faceState = faceSettled;
        store.patch(bubbleId, patch);
        if (!outcome.failure) {
          facePreview(faceSettled).catch(() => {});
        }
        void useSessionStatsStore.getState().hydrate(sessionId);
        endTurn();
        return;
      }

      if (msg?.turn_error) {
        settled = true;
        fail(msg.turn_error);
        endTurn();
        return;
      }

      if (!msg?.delta) return;
      if (bubbleId === null) {
        clearTyping();
        bubbleId = store.add({
          kind: "bot",
          text: "",
          streaming: true,
          ts: new Date().toISOString(),
        });
      }
      store.appendText(bubbleId, msg.delta);
    };

    armIdle();
    dialogueChatStream(
      text,
      sessionId,
      onDelta,
      pinnedIds.length ? pinnedIds : undefined
    ).catch((err) => {
      if (settled) return;
      settled = true;
      fail(String(err));
      endTurn();
    });
  },
  [chat]
  );

  const send = useCallback(
    (raw: string, meta?: ComposerSendMeta) => {
      const text = raw.trim();
      const pins = meta?.pinnedSkills ?? [];
      if (!text && pins.length === 0) return;
      beginTurn(text, null, pins);
    },
    [beginTurn]
  );

  /** 失败气泡「重试」：去掉失败 bot，复用上一句 user，不插第二条用户气泡。 */
  const retry = useCallback(
    (botMessageId: number) => {
      if (chat.getState().chatting) return;
      const msgs = chat.getState().messages;
      const idx = msgs.findIndex((m) => m.id === botMessageId);
      if (idx < 0) return;
      let userId: number | null = null;
      let userText = "";
      let pins: { id: string; name: string }[] | undefined;
      for (let i = idx - 1; i >= 0; i--) {
        if (msgs[i].kind === "user") {
          userId = msgs[i].id;
          userText = msgs[i].text;
          pins = msgs[i].pinnedSkills;
          break;
        }
      }
      if (userId === null) return;
      if (!userText.trim() && !(pins && pins.length)) return;
      chat.getState().remove(botMessageId);
      beginTurn(userText.trim(), userId, pins);
    },
    [beginTurn, chat]
  );

  /** W1-T9：立场命中后「换个说法」——同轮最多一次，不静默改写。 */
  const regenerate = useCallback(
    (botMessageId: number) => {
      if (chat.getState().chatting) return;
      const msgs = chat.getState().messages;
      const idx = msgs.findIndex((m) => m.id === botMessageId);
      if (idx < 0) return;
      const bot = msgs[idx];
      const f = bot.filter;
      if (
        !f?.unconditional_affirmation &&
        !f?.hedged_disagreement
      ) {
        return;
      }
      let userId: number | null = null;
      let userText = "";
      let pins: { id: string; name: string }[] | undefined;
      for (let i = idx - 1; i >= 0; i--) {
        if (msgs[i].kind === "user") {
          userId = msgs[i].id;
          userText = msgs[i].text;
          pins = msgs[i].pinnedSkills;
          if (msgs[i].regenUsed) return;
          break;
        }
      }
      if (userId === null) return;
      if (!userText.trim() && !(pins && pins.length)) return;
      chat.getState().patch(userId, { regenUsed: true });
      chat.getState().remove(botMessageId);
      beginTurn(userText.trim(), userId, pins);
    },
    [beginTurn, chat]
  );

  /** 用户气泡「编辑」：截断后续 → 改文案 → 重发（复用同一气泡）。 */
  const editResend = useCallback(
    async (userMessageId: number, raw: string) => {
      if (chat.getState().chatting) return;
      const text = raw.trim();
      const msgs = chat.getState().messages;
      const idx = msgs.findIndex((m) => m.id === userMessageId);
      if (idx < 0) return;
      const user = msgs[idx];
      if (user.kind !== "user") return;
      const pins = user.pinnedSkills;
      if (!text && !(pins && pins.length)) return;

      if (inTauri && (user.eventId || user.turnId)) {
        const sessionId = useSessionStore.getState().currentId;
        try {
          await dialogueRewind(sessionId, {
            fromEventId: user.eventId,
            fromTurnId: user.turnId,
          });
        } catch {
          toast("截断历史失败，没有改动");
          return;
        }
      }

      chat.getState().trimAfter(userMessageId);
      chat.getState().patch(userMessageId, {
        text,
        eventId: undefined,
        turnId: undefined,
        regenUsed: undefined,
      });
      beginTurn(text, userMessageId, pins);
    },
    [beginTurn, chat]
  );

  return { send, chatting, cancel, retry, regenerate, editResend };
}
