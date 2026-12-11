"use client";

// Companion 对话页：自适应左会话栏/抽屉 + ChatChrome + 居中阅读栏消息流 + 浮起 Composer。
// 主动搭话等事件在 useAppEvents；消息在 chatStore。
import { useCallback, useEffect, useRef, useState } from "react";
import { ArtifactPreview, usePreviewWide } from "./ArtifactPreview";
import { MessageBubble } from "./MessageBubble";
import { Composer } from "./Composer";
import { SessionDrawer } from "./SessionDrawer";
import { ChatChrome } from "@/components/layout/ChatChrome";
import { EmptyStateFace } from "@/components/chat/EmptyStateFace";
import { useChat } from "@/hooks/useChat";
import { useChatStore, type ChatMessage } from "@/lib/stores/chatStore";
import { subscribeSessionHydrated, useSessionStore } from "@/lib/stores/sessionStore";
import { useSessionStatsStore } from "@/lib/stores/useSessionStatsStore";
import { useUiStore } from "@/lib/stores/uiStore";
import { dialogueHistory } from "@/lib/commands";
import { inTauri } from "@/lib/tauriInvoke";
import { StatePanel } from "@/components/ui/StatePanel";
import { cn } from "@/lib/cn";
import { sessScrim } from "./sessionDrawerClasses";
import { toBottom, toBottomSvg } from "./bubbleClasses";

const STARTER_PROMPTS = [
  "在忙什么？",
  "帮我记一下今天的事",
  "帮我理一理手头的事",
];

/** 原 empty.css .chip；motion-reduce 已在工具类上。 */
const starterChipClass =
  "min-h-touch cursor-pointer rounded-pill border border-solid border-line bg-card px-s4 py-2.5 font-[inherit] font-normal text-[13px] leading-normal text-ink shadow-[0_1px_2px_var(--line-soft)] transition-[color,border-color,background,transform,box-shadow] duration-[0.16s] ease-[ease] hover:-translate-y-px hover:border-accent hover:bg-accent-wash hover:text-accent-ink hover:shadow-[0_4px_14px_color-mix(in_srgb,var(--accent)_12%,transparent)] active:translate-y-0 focus-visible:border-accent focus-visible:outline-none focus-visible:shadow-focus motion-reduce:transition-none motion-reduce:hover:translate-y-0";

const workspaceClass =
  "relative flex min-h-0 min-w-0 flex-1 -mx-s3 -mt-s2 -mb-2.5 bg-bg bg-[radial-gradient(ellipse_68%_42%_at_50%_8%,color-mix(in_srgb,var(--accent)_6%,transparent),transparent_70%)]";

/** 类名 messages：测试与历史钩子；窄屏 padding 已在工具类。 */
const messagesClass =
  "messages flex min-h-0 flex-1 flex-col overflow-y-auto px-s4 pb-s3 pt-3.5 [scrollbar-color:var(--line)_transparent] [scrollbar-width:thin] [&::-webkit-scrollbar]:w-1.5 [&::-webkit-scrollbar-thumb]:rounded-pill [&::-webkit-scrollbar-thumb]:bg-transparent [&::-webkit-scrollbar-track]:bg-transparent [&:hover::-webkit-scrollbar-thumb]:bg-line max-[540px]:px-3 max-[540px]:pb-2.5 max-[540px]:pt-3";

type HistoryStatus = "idle" | "loading" | "ready" | "error";

function nearBottom(el: HTMLElement) {
  return el.scrollHeight - el.scrollTop - el.clientHeight < 56;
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
  const previewPath = useUiStore((s) => s.artifactPreviewPath);
  const previewReload = useUiStore((s) => s.artifactPreviewReload);
  const previewWide = usePreviewWide();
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

  // mermaid 等异步撑高不改 messages 引用：贴底时跟随内容高度，否则滚不到最新
  useEffect(() => {
    const el = scrollRef.current;
    const inner = el?.firstElementChild;
    if (!el || !inner || typeof ResizeObserver === "undefined") return;
    let lastH = el.scrollHeight;
    const ro = new ResizeObserver(() => {
      const cur = scrollRef.current;
      if (!cur) return;
      const h = cur.scrollHeight;
      if (h === lastH) return;
      lastH = h;
      if (pinnedRef.current) {
        setScrollTopSafe(cur.scrollHeight);
      } else {
        syncToBottom();
      }
    });
    ro.observe(inner);
    return () => ro.disconnect();
  }, [setScrollTopSafe, syncToBottom]);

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
    let cancelled = false;

    const replay = () => {
      if (cancelled) return;
      if (useUiStore.getState().artifactPreviewPath !== null) {
        useUiStore.getState().setArtifactPreviewPath(null);
      }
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
    };

    // 指针还在从本地恢复时先别拉历史，否则会先闪一屏默认会话。
    if (!useSessionStore.persist.hasHydrated() && inTauri) {
      setHistoryStatus("loading");
    }
    const unsub = subscribeSessionHydrated(() => {
      if (!cancelled) replay();
    });
    return () => {
      cancelled = true;
      unsub();
    };
  }, [currentId]);

  useEffect(() => {
    void useSessionStore.getState().load();
  }, []);

  const empty = messages.length === 0;
  const showHistoryLoading = empty && historyStatus === "loading";
  const showHistoryError = empty && historyStatus === "error";

  return (
    <div className={cn(workspaceClass, drawerOpen && "drawer-open")}>
      <SessionDrawer open={drawerOpen} onClose={closeDrawer} busy={chatting} />

      <div className="flex min-h-0 min-w-0 flex-1 flex-col">
        <ChatChrome />

        <div className="relative flex min-h-0 flex-1 flex-col">
          <div className={messagesClass} ref={scrollRef} onScroll={onMessagesScroll}>
            <div
              className={cn(
                "mx-auto flex w-full max-w-reading flex-1 flex-col gap-s3",
                empty ? "justify-center" : "min-[520px]:pl-s1"
              )}
            >
              {showHistoryLoading && (
                <StatePanel
                  className="mx-0 my-auto w-[min(100%,420px)]"
                  kind="loading"
                  title="正在读取对话"
                  description="把这个会话里最近的消息搬回来。"
                />
              )}
              {showHistoryError && (
                <StatePanel
                  className="mx-0 my-auto w-[min(100%,420px)]"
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
                <div className="empty mx-0 my-auto flex flex-col items-center px-s3 pb-8 pt-6 text-center animate-fade-in-slow motion-reduce:animate-none">
                  <EmptyStateFace />
                  <p className="mt-3 max-w-[28ch] text-[14px] font-[550] leading-[1.45] tracking-[-0.01em] text-ink">
                    还没聊过
                  </p>
                  <p className="mt-1.5 max-w-[32ch] text-[12.5px] leading-[1.55] text-muted">
                    从一句小事开始就好。
                  </p>
                  <div className="mt-s5 flex max-w-[540px] flex-wrap justify-center gap-s2">
                    {STARTER_PROMPTS.map((prompt) => (
                      <button
                        key={prompt}
                        type="button"
                        className={starterChipClass}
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
              className={toBottom}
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
              <svg viewBox="0 0 24 24" aria-hidden="true" className={toBottomSvg}>
                <line x1="12" y1="5" x2="12" y2="19" />
                <polyline points="6 13 12 19 18 13" />
              </svg>
            </button>
          )}
        </div>

        <Composer onSend={send} onCancel={cancel} chatBusy={chatting} showPet={!empty} />
      </div>

      {previewPath && previewWide ? (
        <ArtifactPreview
          path={previewPath}
          reload={previewReload}
          layout="dock"
          onClose={() => useUiStore.getState().setArtifactPreviewPath(null)}
        />
      ) : null}
      {previewPath && !previewWide ? (
        <>
          <button
            type="button"
            data-testid="artifact-preview-scrim"
            aria-label="关闭预览"
            className={sessScrim(true)}
            onClick={() => useUiStore.getState().setArtifactPreviewPath(null)}
          />
          <ArtifactPreview
            path={previewPath}
            reload={previewReload}
            layout="overlay"
            onClose={() => useUiStore.getState().setArtifactPreviewPath(null)}
          />
        </>
      ) : null}
    </div>
  );
}
