"use client";

// Companion 对话页：自适应左会话栏/抽屉 + ChatChrome + 居中阅读栏消息流 + 浮起 Composer。
// 主动搭话等事件在 useAppEvents；消息在 chatStore。
import { useCallback, useEffect, useRef, useState } from "react";
import { MessageBubble } from "./MessageBubble";
import { Composer } from "./Composer";
import { SessionDrawer } from "./SessionDrawer";
import { ChatChrome } from "@/components/layout/ChatChrome";
import { PokeFace } from "@/components/face/PokeFace";
import { MOOD_COLORS, MOODS } from "@/components/face/frames";
import { useFaceFrame } from "@/hooks/useFaceFrame";
import { useChat } from "@/hooks/useChat";
import { useChatStore, type ChatMessage } from "@/lib/stores/chatStore";
import { useSessionStore } from "@/lib/stores/sessionStore";
import { useSessionStatsStore } from "@/lib/stores/useSessionStatsStore";
import { useUiStore } from "@/lib/stores/uiStore";
import { usePersonaStore } from "@/lib/stores/personaStore";
import { dialogueHistory } from "@/lib/commands";
import { inTauri } from "@/lib/tauriInvoke";
import { StatePanel } from "@/components/ui/StatePanel";

const STARTER_PROMPTS = [
  "在忙什么？",
  "帮我记一下今天的事",
  "帮我理一理手头的事",
];

type HistoryStatus = "idle" | "loading" | "ready" | "error";

function nearBottom(el: HTMLElement) {
  return el.scrollHeight - el.scrollTop - el.clientHeight < 56;
}

/** 空态大脸：单独挂 useFaceFrame，避免有消息时整页 600ms 重渲。 */
function EmptyStateFace() {
  const frame = useFaceFrame();
  const name = usePersonaStore((s) => s.name);
  const faceState = useUiStore((s) => s.faceState);
  const ensurePersona = usePersonaStore((s) => s.ensureLoaded);
  useEffect(() => {
    ensurePersona();
  }, [ensurePersona]);

  const mood = MOODS[faceState] ?? MOODS.calm;
  const dotColor = MOOD_COLORS[faceState] ?? MOOD_COLORS.calm;

  return (
    <div className="empty-face">
      <div className="empty-halo">
        <PokeFace size="lg" frame={frame} />
      </div>
      <div className="empty-identity">
        <h1 className="empty-title">{name}</h1>
        <span className="empty-mood">
          {/* 动态情绪点色值随 faceState 切换 */}
          <i className="mood-dot" style={{ background: dotColor }} aria-hidden="true" />
          <span>{mood}</span>
        </span>
      </div>
    </div>
  );
}

/** 把 DB 里的最近消息流映射成气泡：assistant 行若无前导 user 行即主动搭话。
 *  时间不进气泡体（2026-11-23 用户裁决）：日期只在操作条的 msg-time 里。
 *  eventId / ts 透传（spec-s8）：操作条的时间显示与「查看详情」反查入口。 */
function bubblesFromHistory(
  rows: { id: number; ts: string; role: "user" | "assistant"; content: string }[]
): Omit<ChatMessage, "id">[] {
  const out: Omit<ChatMessage, "id">[] = [];
  let pendingUser = false;
  for (const r of rows) {
    if (r.role === "user") {
      pendingUser = true;
      out.push({ kind: "user", text: r.content, ts: r.ts, eventId: r.id });
    } else {
      const proactive = !pendingUser;
      pendingUser = false;
      out.push({ kind: "bot", text: r.content, proactive, ts: r.ts, eventId: r.id });
    }
  }
  return out;
}

export function ChatPane() {
  const messages = useChatStore((s) => s.messages);
  const { send, chatting, cancel, retry, regenerate } = useChat();
  const currentId = useSessionStore((s) => s.currentId);
  const drawerOpen = useUiStore((s) => s.sessionDrawerOpen);
  const setDrawerOpen = useUiStore((s) => s.setSessionDrawerOpen);
  const closeDrawer = useCallback(() => setDrawerOpen(false), [setDrawerOpen]);
  const scrollRef = useRef<HTMLDivElement>(null);
  const [showToBottom, setShowToBottom] = useState(false);
  // 初值不可依赖 inTauri：静态导出预渲染时为 false，Tauri 水合时为 true，
  // 会在「空态」与 StatePanel skeleton(<span>) 之间失配（hydration error）。
  // 加载态只在 useEffect 里切换（对齐 BoundaryCard mounted 门闩）。
  const [historyStatus, setHistoryStatus] = useState<HistoryStatus>("idle");

  // —— 分页回放状态（refs：不参与渲染，避免 onScroll 高频重渲） ——
  const PAGE_SIZE = 30;
  const SCROLL_TOP_TRIGGER = 80;
  const oldestIdRef = useRef<number | null>(null);
  const hasMoreRef = useRef(true);
  const loadingRef = useRef(false);
  const restoreRef = useRef<{ prevHeight: number; prevTop: number } | null>(null);
  const jumpedRef = useRef(false);
  const pinnedRef = useRef(true);
  const programmaticScrollRef = useRef(false);

  const syncToBottom = useCallback(() => {
    const el = scrollRef.current;
    if (!el) return;
    const next = !nearBottom(el) && el.scrollHeight > el.clientHeight;
    setShowToBottom((prev) => (prev === next ? prev : next));
  }, []);

  const setScrollTopSafe = useCallback(
    (top: number) => {
      const el = scrollRef.current;
      if (!el) return;
      programmaticScrollRef.current = true;
      el.scrollTop = top;
      requestAnimationFrame(() => {
        programmaticScrollRef.current = false;
        syncToBottom();
      });
    },
    [syncToBottom]
  );

  const stick = useCallback(() => {
    const el = scrollRef.current;
    if (!el) return;
    setScrollTopSafe(el.scrollHeight);
  }, [setScrollTopSafe]);

  useEffect(() => {
    const el = scrollRef.current;
    if (!el || messages.length === 0) return;
    if (restoreRef.current) {
      const { prevHeight, prevTop } = restoreRef.current;
      restoreRef.current = null;
      pinnedRef.current = false;
      requestAnimationFrame(() => {
        const cur = scrollRef.current;
        if (!cur) return;
        setScrollTopSafe(cur.scrollHeight - prevHeight + prevTop);
      });
    } else if (!jumpedRef.current) {
      jumpedRef.current = true;
      pinnedRef.current = true;
      requestAnimationFrame(() => {
        const cur = scrollRef.current;
        if (!cur) return;
        setScrollTopSafe(cur.scrollHeight);
      });
    } else if (pinnedRef.current) {
      requestAnimationFrame(() => {
        const cur = scrollRef.current;
        if (!cur || !pinnedRef.current) return;
        setScrollTopSafe(cur.scrollHeight);
      });
    } else {
      syncToBottom();
    }
  }, [messages, setScrollTopSafe, syncToBottom]);

  const loadOlder = useCallback(async () => {
    if (!inTauri || loadingRef.current || !hasMoreRef.current) return;
    const before = oldestIdRef.current;
    if (before === null) return;
    loadingRef.current = true;
    try {
      const rows = await dialogueHistory(currentId, PAGE_SIZE, before);
      if (rows.length === 0) {
        hasMoreRef.current = false;
        return;
      }
      if (rows.length < PAGE_SIZE) hasMoreRef.current = false;
      oldestIdRef.current = rows[0].id;
      const el = scrollRef.current;
      if (el) restoreRef.current = { prevHeight: el.scrollHeight, prevTop: el.scrollTop };
      useChatStore.getState().prepend(bubblesFromHistory(rows));
    } catch {
      hasMoreRef.current = false;
    } finally {
      loadingRef.current = false;
    }
  }, [currentId]);

  function onMessagesScroll() {
    const el = scrollRef.current;
    if (!el) return;
    if (!programmaticScrollRef.current) {
      pinnedRef.current = nearBottom(el);
      syncToBottom();
    }
    if (el.scrollTop <= SCROLL_TOP_TRIGGER) void loadOlder();
  }

  useEffect(() => {
    document.querySelector<HTMLTextAreaElement>(".composer textarea")?.focus({
      preventScroll: true,
    });
  }, []);

  const loadedSessionRef = useRef<string | null>(null);
  useEffect(() => {
    const switching =
      loadedSessionRef.current !== null && loadedSessionRef.current !== currentId;
    loadedSessionRef.current = currentId;
    void useSessionStatsStore.getState().loadEnabled();
    void useSessionStatsStore.getState().hydrate(currentId);

    const store = useChatStore.getState();
    if (switching) {
      store.reset();
      oldestIdRef.current = null;
      hasMoreRef.current = true;
      restoreRef.current = null;
      jumpedRef.current = false;
      pinnedRef.current = true;
      setHistoryStatus(inTauri ? "loading" : "ready");
    } else if (store.messages.length > 0) {
      setHistoryStatus("ready");
      return;
    }
    if (!inTauri) {
      setHistoryStatus("ready");
      return;
    }

    let cancelled = false;
    setHistoryStatus("loading");
    void (async () => {
      try {
        const rows = await dialogueHistory(currentId, PAGE_SIZE);
        if (cancelled || useChatStore.getState().messages.length > 0) {
          if (!cancelled) setHistoryStatus("ready");
          return;
        }
        if (rows.length === 0) {
          setHistoryStatus("ready");
          return;
        }
        oldestIdRef.current = rows[0].id;
        hasMoreRef.current = rows.length === PAGE_SIZE;
        useChatStore.getState().prefill(bubblesFromHistory(rows));
        setHistoryStatus("ready");
      } catch {
        // 历史读不到仍允许开聊，但给出可恢复提示。
        if (!cancelled) setHistoryStatus("error");
      }
    })();
    return () => {
      cancelled = true;
    };
  }, [currentId]);

  useEffect(() => {
    void useSessionStore.getState().load();
  }, []);

  const empty = messages.length === 0;
  const showHistoryLoading = empty && historyStatus === "loading";
  const showHistoryError = empty && historyStatus === "error";

  return (
    <div className={`chat-workspace${drawerOpen ? " drawer-open" : ""}`}>
      <SessionDrawer open={drawerOpen} onClose={closeDrawer} busy={chatting} />

      <div className="chat-main">
        <ChatChrome />

        <div className="chat-body">
          <div className="messages" ref={scrollRef} onScroll={onMessagesScroll}>
            <div
              className={`messages-col${empty ? " is-empty" : ""}${empty ? "" : " has-presence"}`}
            >
              {showHistoryLoading && (
                <StatePanel
                  className="chat-state"
                  kind="loading"
                  title="正在读取对话"
                  description="把这个会话里最近的消息搬回来。"
                />
              )}
              {showHistoryError && (
                <StatePanel
                  className="chat-state"
                  kind="error"
                  title="历史读不到"
                  description="不影响继续聊。稍后可再试一次，或直接发第一条消息。"
                  actionLabel="重试读取"
                  onAction={() => {
                    setHistoryStatus("loading");
                    void (async () => {
                      try {
                        const rows = await dialogueHistory(currentId, PAGE_SIZE);
                        if (rows.length > 0) {
                          oldestIdRef.current = rows[0].id;
                          hasMoreRef.current = rows.length === PAGE_SIZE;
                          useChatStore.getState().prefill(bubblesFromHistory(rows));
                        }
                        setHistoryStatus("ready");
                      } catch {
                        setHistoryStatus("error");
                      }
                    })();
                  }}
                />
              )}
              {empty && historyStatus === "ready" && (
                <div className="empty">
                  <EmptyStateFace />
                  <p className="empty-hint">还没聊过</p>
                  <p className="empty-sub">从一句小事开始就好。</p>
                  <div className="chips">
                    {STARTER_PROMPTS.map((prompt) => (
                      <button
                        key={prompt}
                        type="button"
                        className="chip"
                        onClick={() => send(prompt)}
                      >
                        {prompt}
                      </button>
                    ))}
                  </div>
                </div>
              )}
              {!empty &&
                messages.map((m: ChatMessage) => (
                  <MessageBubble
                    key={m.id}
                    message={m}
                    onStick={stick}
                    onRetry={m.kind === "bot" && m.failure?.retryable ? retry : undefined}
                    onRegenerate={m.kind === "bot" ? regenerate : undefined}
                  />
                ))}
            </div>
          </div>
          {showToBottom && (
            <button
              type="button"
              className="to-bottom"
              aria-label="回到最新"
              title="回到最新"
              onClick={() => {
                const el = scrollRef.current;
                if (!el) return;
                programmaticScrollRef.current = true;
                el.scrollTo({ top: el.scrollHeight, behavior: "smooth" });
                requestAnimationFrame(() => {
                  programmaticScrollRef.current = false;
                  syncToBottom();
                });
              }}
            >
              <svg viewBox="0 0 24 24" aria-hidden="true">
                <line x1="12" y1="5" x2="12" y2="19" />
                <polyline points="6 13 12 19 18 13" />
              </svg>
            </button>
          )}
        </div>

        <Composer onSend={send} onCancel={cancel} chatBusy={chatting} showPet={!empty} />
      </div>
    </div>
  );
}
