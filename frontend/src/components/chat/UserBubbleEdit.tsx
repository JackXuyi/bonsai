"use client";

// 用户气泡行内编辑：改文案后从该条重发（后续轮次截断）。
import { useEffect, useRef, useState } from "react";
import { isImeKey, shouldBlockSubmit } from "@/lib/ime";
import {
  bubblePins,
  bubblePin,
  userEditActions,
  userEditBtn,
  userEditBtnPrimary,
  userEditForm,
  userEditTextarea,
} from "./bubbleClasses";

export function UserBubbleEdit({
  initialText,
  pinnedSkills,
  busy,
  onSubmit,
  onCancel,
}: {
  initialText: string;
  pinnedSkills?: { id: string; name: string }[];
  busy?: boolean;
  onSubmit: (text: string) => void;
  onCancel: () => void;
}) {
  const ref = useRef<HTMLTextAreaElement>(null);
  const composingRef = useRef(false);
  const [value, setValue] = useState(initialText);
  const canSend = value.trim().length > 0 && !busy;

  useEffect(() => {
    const el = ref.current;
    if (!el) return;
    el.focus();
    el.style.height = "auto";
    el.style.height = `${Math.min(el.scrollHeight, 160)}px`;
    const n = el.value.length;
    el.setSelectionRange(n, n);
  }, []);

  function autosize() {
    const el = ref.current;
    if (!el) return;
    el.style.height = "auto";
    el.style.height = `${Math.min(el.scrollHeight, 160)}px`;
  }

  function submit() {
    if (!canSend) return;
    onSubmit(value.trim());
  }

  return (
    <div className={userEditForm}>
      <textarea
        ref={ref}
        className={userEditTextarea}
        value={value}
        rows={2}
        disabled={busy}
        aria-label="编辑消息"
        onChange={(e) => {
          setValue(e.target.value);
          autosize();
        }}
        onCompositionStart={() => {
          composingRef.current = true;
        }}
        onCompositionEnd={() => {
          composingRef.current = false;
        }}
        onKeyDown={(e) => {
          const ime = isImeKey(
            composingRef.current || (e.nativeEvent.isComposing ?? false),
            e.nativeEvent.keyCode
          );
          if (e.key === "Escape") {
            e.preventDefault();
            onCancel();
            return;
          }
          if (shouldBlockSubmit(ime, e.key, e.shiftKey, e.nativeEvent.keyCode))
            return;
          if (e.repeat) return;
          e.preventDefault();
          submit();
        }}
      />
      {pinnedSkills && pinnedSkills.length > 0 ? (
        <span className={bubblePins} aria-label="本轮技能">
          {pinnedSkills.map((p) => (
            <span key={p.id} className={bubblePin}>
              {p.name}
            </span>
          ))}
        </span>
      ) : null}
      <div className={userEditActions}>
        <button
          type="button"
          className={userEditBtn}
          onClick={onCancel}
          disabled={busy}
        >
          取消
        </button>
        <button
          type="button"
          className={userEditBtnPrimary}
          onClick={submit}
          disabled={!canSend}
        >
          发送
        </button>
      </div>
    </div>
  );
}
