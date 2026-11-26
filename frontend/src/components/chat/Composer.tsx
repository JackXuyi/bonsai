"use client";

// composer：浮起条 + ModelChip + IME guard + `/` skill pin + 发送/停
// （plan-chat-first-ui v2 · plan-skill-slash）。
// 授权条挂在 dock 顶部（plan-chat-agent-inline）。
// ChatPet 贴在输入框右上角（注视感）。
import { useCallback, useRef, useState } from "react";
import { shouldBlockSubmit } from "@/lib/ime";
import { ModelChip } from "@/components/chat/ModelChip";
import { ChatPet } from "@/components/chat/ChatPet";
import { InlineApprovalBar } from "@/components/agent/InlineApprovalBar";
import { SkillSlashMenu } from "@/components/chat/SkillSlashMenu";
import { useComposerSkillSlash } from "@/hooks/useComposerSkillSlash";
import type { PinnedSkill } from "@/hooks/useComposerSkillSlash";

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
  const [value, setValue] = useState("");
  /** 待批时藏偷看脸，避免盖住允许/拒绝 */
  const [approvalActive, setApprovalActive] = useState(false);
  const onApprovalActive = useCallback((active: boolean) => {
    setApprovalActive(active);
  }, []);

  const slash = useComposerSkillSlash(ref);
  const canSend =
    (value.trim().length > 0 || slash.pinned.length > 0) && !chatBusy;
  const petVisible = showPet && !approvalActive;

  function autosize() {
    const el = ref.current;
    if (!el) return;
    el.style.height = "auto";
    el.style.height = `${Math.min(el.scrollHeight, 66)}px`;
  }

  function submit() {
    if (!canSend) return;
    const text = value;
    const pinnedSkills = slash.pinned;
    setValue("");
    slash.clearPins();
    slash.closeMenu();
    autosize();
    onSend(text, { pinnedSkills });
  }

  return (
    <div className="composer-dock">
      <InlineApprovalBar placement="dock" onActiveChange={onApprovalActive} />
      <div className="composer-stage">
        {petVisible ? <ChatPet chatting={chatBusy} /> : null}
        <form
          className="composer"
          onSubmit={(e) => {
            e.preventDefault();
            if (canSend) submit();
          }}
        >
          {slash.pinned.length > 0 ? (
            <div className="composer-pins" aria-label="本轮技能">
              {slash.pinned.map((p) => (
                <span key={p.id} className="composer-pin">
                  <span className="composer-pin-label">{p.name}</span>
                  <button
                    type="button"
                    className="composer-pin-x"
                    aria-label={`移除 ${p.name}`}
                    onClick={() => slash.removePin(p.id)}
                  >
                    ×
                  </button>
                </span>
              ))}
            </div>
          ) : null}
          <div className="composer-row">
            <textarea
              ref={ref}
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
                if (slash.onMenuKeyDown(e, value, setValue)) return;
                if (shouldBlockSubmit(e.nativeEvent.isComposing ?? false, e.key, e.shiftKey))
                  return;
                e.preventDefault();
                submit();
              }}
            />
            <ModelChip />
            {chatBusy && onCancel ? (
              <button
                type="button"
                className="send stop"
                aria-label="停止"
                title="叫停这一轮"
                onClick={onCancel}
              >
                <svg viewBox="0 0 24 24" aria-hidden="true">
                  <rect x="7" y="7" width="10" height="10" rx="2" />
                </svg>
              </button>
            ) : (
              <button type="submit" className="send" aria-label="发送" disabled={!canSend}>
                <svg viewBox="0 0 24 24" aria-hidden="true">
                  <line x1="12" y1="19" x2="12" y2="6" />
                  <polyline points="6 12 12 6 18 12" />
                </svg>
              </button>
            )}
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
        </form>
      </div>
    </div>
  );
}
