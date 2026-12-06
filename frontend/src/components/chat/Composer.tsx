"use client";

// composer：浮起双层输入卡片 + ModelChip + `/` skill pin + Ask/Plan/Do + 发送/停
// （plan-chat-first-ui v2 · plan-skill-slash · plan-task-delivery M1）。
// 授权条挂在 dock 顶部（plan-chat-agent-inline）。
// ChatPet 贴在输入框右上角（注视感）。
import { useCallback, useEffect, useRef, useState } from "react";
import { isImeKey, shouldBlockSubmit } from "@/lib/ime";
import { ModelChip } from "@/components/chat/ModelChip";
import { ChatPet } from "@/components/chat/ChatPet";
import { InlineApprovalBar } from "@/components/agent/InlineApprovalBar";
import { SkillSlashMenu } from "@/components/chat/SkillSlashMenu";
import { McpToolsPanel } from "@/components/chat/McpToolsPanel";
import { SessionStatsStrip } from "@/components/chat/SessionStatsStrip";
import { useComposerSkillSlash } from "@/hooks/useComposerSkillSlash";
import type { PinnedSkill } from "@/hooks/useComposerSkillSlash";
import { sessionSetRunMode } from "@/lib/commands";
import { normalizeRunMode, runModeChoices, type RunMode } from "@/lib/sessionPolicy";
import { usePlanStore } from "@/lib/stores/planStore";
import { useSessionStore } from "@/lib/stores/sessionStore";
import { toast, useUiStore } from "@/lib/stores/uiStore";
import { inTauri } from "@/lib/tauriInvoke";
import {
  composerActions,
  composerCol,
  composerDock,
  composerForm,
  composerKbd,
  composerPin,
  composerPinLabel,
  composerPinX,
  composerPins,
  composerRunMode,
  composerRunModeBtn,
  composerStage,
  composerTextarea,
  composerToolBtn,
  composerToolSlash,
  composerToolbar,
  composerTools,
  sendBtn,
  sendStopRect,
  sendSvg,
} from "./composerClasses";

export type ComposerSendMeta = {
  pinnedSkills: PinnedSkill[];
};

export function Composer({
  onSend,
  onCancel,
  chatBusy,
  showPet = true,
  inputRef,
}: {
  onSend: (text: string, meta?: ComposerSendMeta) => void;
  /** 回合进行中显示「停」：叫停后端，不是撤气泡 */
  onCancel?: () => void;
  chatBusy: boolean;
  /** 空会话不显示输入框右上角偷看脸 */
  showPet?: boolean;
  inputRef?: React.RefObject<HTMLTextAreaElement>;
}) {
  const innerRef = useRef<HTMLTextAreaElement>(null);
  const ref = inputRef ?? innerRef;
  /** WKWebView：确认候选的 Enter 可能在 compositionend 之后才到 */
  const composingRef = useRef(false);
  const [value, setValue] = useState("");
  const [toolsOpen, setToolsOpen] = useState(false);
  /** 待批时藏偷看脸，避免盖住允许/拒绝 */
  const [approvalActive, setApprovalActive] = useState(false);
  const onApprovalActive = useCallback((active: boolean) => {
    setApprovalActive(active);
  }, []);

  const slash = useComposerSkillSlash(ref);
  const sessionId = useSessionStore((s) => s.currentId);
  const sessions = useSessionStore((s) => s.list);
  const loadSessions = useSessionStore((s) => s.load);
  const dismissLivePlan = usePlanStore((s) => s.dismissLive);
  const composerPrefill = useUiStore((s) => s.composerPrefill);
  const runMode = normalizeRunMode(
    sessions.find((s) => s.id === sessionId)?.runMode,
  );
  const canSend =
    (value.trim().length > 0 || slash.pinned.length > 0) && !chatBusy;
  const petVisible = showPet && !approvalActive;

  useEffect(() => {
    if (composerPrefill == null) return;
    setValue(composerPrefill);
    useUiStore.getState().setComposerPrefill(null);
    requestAnimationFrame(() => {
      const el = ref.current;
      if (!el) return;
      el.style.height = "auto";
      el.style.height = `${Math.min(el.scrollHeight, 160)}px`;
      el.focus();
      const n = el.value.length;
      el.setSelectionRange(n, n);
    });
  }, [composerPrefill, ref]);

  async function setRunMode(next: RunMode) {
    if (next === runMode || !inTauri || chatBusy) return;
    try {
      await sessionSetRunMode(sessionId, next);
      dismissLivePlan();
      await loadSessions();
    } catch {
      toast("切换运行模式失败");
    }
  }

  function autosize() {
    const el = ref.current;
    if (!el) return;
    el.style.height = "auto";
    el.style.height = `${Math.min(el.scrollHeight, 160)}px`;
  }

  function submit() {
    if (!canSend) return;
    const text = value;
    const pinnedSkills = slash.pinned;
    setValue("");
    slash.clearPins();
    slash.closeMenu();
    setToolsOpen(false);
    if (ref.current) ref.current.style.height = "auto";
    onSend(text, { pinnedSkills });
  }

  function triggerSlash() {
    const el = ref.current;
    if (!el) return;
    if (slash.menuOpen) {
      slash.closeMenu();
      el.focus();
      return;
    }
    const start = el.selectionStart ?? value.length;
    const end = el.selectionEnd ?? start;
    const prefix = value.slice(0, start);
    const needsSpace = prefix.length > 0 && !/\s$/.test(prefix);
    const insert = needsSpace ? " /" : "/";
    const next = `${prefix}${insert}${value.slice(end)}`;
    const cursor = start + insert.length;
    setValue(next);
    slash.syncSlashFromValue(next, cursor);
    requestAnimationFrame(() => {
      autosize();
      el.focus();
      el.setSelectionRange(cursor, cursor);
    });
  }

  return (
    <div className={composerDock}>
      <div className={composerCol}>
        <InlineApprovalBar placement="dock" onActiveChange={onApprovalActive} />
        <div className={composerStage}>
          {petVisible ? <ChatPet chatting={chatBusy} /> : null}
          <form
            className={composerForm}
            onSubmit={(e) => {
              e.preventDefault();
              if (canSend) submit();
            }}
          >
            {slash.pinned.length > 0 ? (
              <div className={composerPins} aria-label="本轮技能">
                {slash.pinned.map((p) => (
                  <span key={p.id} className={composerPin}>
                    <span className={composerPinLabel}>{p.name}</span>
                    <button
                      type="button"
                      className={composerPinX}
                      aria-label={`移除 ${p.name}`}
                      onClick={() => slash.removePin(p.id)}
                    >
                      ×
                    </button>
                  </span>
                ))}
              </div>
            ) : null}

            <textarea
              ref={ref}
              className={composerTextarea}
              rows={1}
              placeholder={
                slash.pinned.length > 0 ? "说点什么，或直接发送…" : "说点什么…（/ 选技能）"
              }
              autoComplete="off"
              spellCheck={false}
              value={value}
              onChange={(e) => {
                const next = e.target.value;
                setValue(next);
                autosize();
                slash.syncSlashFromValue(next, e.target.selectionStart);
              }}
              onClick={(e) => {
                slash.syncSlashFromValue(value, e.currentTarget.selectionStart);
              }}
              onCompositionStart={() => {
                composingRef.current = true;
              }}
              onCompositionEnd={() => {
                // 让同一次回车先走完 keydown，再清组字标记
                requestAnimationFrame(() => {
                  composingRef.current = false;
                });
              }}
              onKeyUp={(e) => {
                if (
                  e.key === "ArrowLeft" ||
                  e.key === "ArrowRight" ||
                  e.key === "Home" ||
                  e.key === "End"
                ) {
                  slash.syncSlashFromValue(value, e.currentTarget.selectionStart);
                }
              }}
              onKeyDown={(e) => {
                const ime = isImeKey(
                  composingRef.current || (e.nativeEvent.isComposing ?? false),
                  e.nativeEvent.keyCode
                );
                if (slash.onMenuKeyDown(e, value, setValue, ime)) return;
                if (shouldBlockSubmit(ime, e.key, e.shiftKey, e.nativeEvent.keyCode))
                  return;
                if (e.repeat) return;
                e.preventDefault();
                submit();
              }}
            />

            <div className={composerToolbar}>
              <div className={composerTools}>
                <div
                  className={composerRunMode}
                  role="radiogroup"
                  aria-label="运行模式"
                >
                  {runModeChoices().map((choice) => (
                    <button
                      key={choice.id}
                      type="button"
                      role="radio"
                      aria-checked={runMode === choice.id}
                      className={composerRunModeBtn(runMode === choice.id)}
                      title={choice.hint}
                      disabled={chatBusy}
                      onClick={() => void setRunMode(choice.id)}
                    >
                      {choice.label}
                    </button>
                  ))}
                </div>
                <button
                  type="button"
                  className={composerToolBtn(slash.menuOpen)}
                  aria-label="选择技能"
                  aria-expanded={slash.menuOpen}
                  title="选择本轮技能（/）"
                  onClick={() => {
                    setToolsOpen(false);
                    triggerSlash();
                  }}
                >
                  <span className={composerToolSlash} aria-hidden="true">
                    /
                  </span>
                  <span>技能</span>
                </button>
                <button
                  type="button"
                  className={composerToolBtn(toolsOpen)}
                  aria-label="可用 MCP 工具"
                  aria-expanded={toolsOpen}
                  title="查看已启用的 MCP 工具"
                  data-testid="composer-mcp-tools"
                  onClick={() => {
                    slash.closeMenu();
                    setToolsOpen((v) => !v);
                  }}
                >
                  <span>工具</span>
                </button>
                <span className={composerKbd} aria-hidden="true">
                  Enter 发送
                </span>
              </div>

              <div className={composerActions}>
                <ModelChip />
                {chatBusy && onCancel ? (
                  <button
                    type="button"
                    className={sendBtn(true)}
                    aria-label="停止"
                    title="叫停这一轮"
                    onClick={onCancel}
                  >
                    <svg viewBox="0 0 24 24" aria-hidden="true" className={sendSvg}>
                      <rect
                        x="7"
                        y="7"
                        width="10"
                        height="10"
                        rx="2"
                        className={sendStopRect}
                      />
                    </svg>
                  </button>
                ) : (
                  <button
                    type="submit"
                    className={sendBtn(false)}
                    aria-label="发送"
                    disabled={!canSend}
                  >
                    <svg viewBox="0 0 24 24" aria-hidden="true" className={sendSvg}>
                      <line x1="12" y1="19" x2="12" y2="6" />
                      <polyline points="6 12 12 6 18 12" />
                    </svg>
                  </button>
                )}
              </div>
            </div>

            {slash.menuOpen ? (
              <SkillSlashMenu
                items={slash.filtered}
                activeIndex={slash.activeIndex}
                onHover={slash.setActiveIndex}
                onPick={(s) => slash.pick(s, value, setValue)}
                capped={slash.capped}
              />
            ) : null}
            <McpToolsPanel
              open={toolsOpen}
              onClose={() => setToolsOpen(false)}
              onInsert={(text) => {
                setValue((prev) => {
                  const next = prev.trim() ? `${prev.trimEnd()} ${text}` : text;
                  return next;
                });
                requestAnimationFrame(() => {
                  const el = ref.current;
                  if (!el) return;
                  el.style.height = "auto";
                  el.style.height = `${Math.min(el.scrollHeight, 160)}px`;
                  el.focus();
                  const n = el.value.length;
                  el.setSelectionRange(n, n);
                });
              }}
            />
          </form>
          <SessionStatsStrip />
        </div>
      </div>
    </div>
  );
}
