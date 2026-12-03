"use client";

// Composer `/` 状态机（plan-skill-slash）：列表加载、触发检测、chip 上限。
import { useCallback, useEffect, useMemo, useState } from "react";
import { skillList } from "@/lib/commands";
import { inTauri } from "@/lib/tauriInvoke";
import { toast } from "@/lib/stores/uiStore";
import {
  detectSlashQuery,
  filterSkills,
  MAX_PINNED_SKILLS,
  stripSlashQuery,
  toSlashCandidates,
  type SkillPick,
  type SlashQuery,
} from "@/lib/skillSlash";

export type PinnedSkill = SkillPick;

export function useComposerSkillSlash(textareaRef: React.RefObject<HTMLTextAreaElement | null>) {
  const [catalog, setCatalog] = useState<SkillPick[]>([]);
  const [pinned, setPinned] = useState<PinnedSkill[]>([]);
  const [slash, setSlash] = useState<SlashQuery | null>(null);
  const [activeIndex, setActiveIndex] = useState(0);

  useEffect(() => {
    if (!inTauri) return;
    let cancelled = false;
    skillList()
      .then((rows) => {
        if (!cancelled) setCatalog(toSlashCandidates(rows));
      })
      .catch(() => {
        /* 列表失败不挡输入；打开 / 时再空态 */
      });
    return () => {
      cancelled = true;
    };
  }, []);

  const filtered = useMemo(
    () => (slash ? filterSkills(catalog, slash.query) : []),
    [catalog, slash]
  );

  const capped = pinned.length >= MAX_PINNED_SKILLS;
  const menuOpen = slash !== null;

  const syncSlashFromValue = useCallback(
    (value: string, cursor: number | null) => {
      const el = textareaRef.current;
      const c = cursor ?? el?.selectionStart ?? value.length;
      const next = detectSlashQuery(value, c);
      setSlash(next);
      setActiveIndex(0);
    },
    [textareaRef]
  );

  const closeMenu = useCallback(() => {
    setSlash(null);
    setActiveIndex(0);
  }, []);

  const removePin = useCallback((id: string) => {
    setPinned((prev) => prev.filter((p) => p.id !== id));
  }, []);

  const clearPins = useCallback(() => setPinned([]), []);

  const pick = useCallback(
    (skill: SkillPick, value: string, setValue: (v: string) => void) => {
      if (!slash) return;
      if (pinned.some((p) => p.id === skill.id)) {
        toast("已经加过这个技能了");
        const stripped = stripSlashQuery(value, slash);
        setValue(stripped.value);
        closeMenu();
        queueMicrotask(() => {
          const el = textareaRef.current;
          if (el) {
            el.focus();
            el.setSelectionRange(stripped.cursor, stripped.cursor);
          }
        });
        return;
      }
      if (pinned.length >= MAX_PINNED_SKILLS) {
        toast("本轮最多 2 个技能");
        return;
      }
      const stripped = stripSlashQuery(value, slash);
      setValue(stripped.value);
      setPinned((prev) => [...prev, skill]);
      closeMenu();
      queueMicrotask(() => {
        const el = textareaRef.current;
        if (el) {
          el.focus();
          el.setSelectionRange(stripped.cursor, stripped.cursor);
        }
      });
    },
    [slash, pinned, closeMenu, textareaRef]
  );

  const onMenuKeyDown = useCallback(
    (
      e: React.KeyboardEvent,
      value: string,
      setValue: (v: string) => void,
      ime = false
    ): boolean => {
      if (!menuOpen) return false;
      if (e.key === "Escape") {
        e.preventDefault();
        closeMenu();
        return true;
      }
      if (e.key === "ArrowDown") {
        e.preventDefault();
        if (filtered.length === 0) return true;
        setActiveIndex((i) => (i + 1) % filtered.length);
        return true;
      }
      if (e.key === "ArrowUp") {
        e.preventDefault();
        if (filtered.length === 0) return true;
        setActiveIndex((i) => (i - 1 + filtered.length) % filtered.length);
        return true;
      }
      // IME 回车确认候选时不要当成选技能
      if (e.key === "Enter" && !e.shiftKey && !ime) {
        const item = filtered[activeIndex];
        if (item && !capped) {
          e.preventDefault();
          pick(item, value, setValue);
          return true;
        }
      }
      return false;
    },
    [menuOpen, filtered, activeIndex, capped, closeMenu, pick]
  );

  return {
    pinned,
    menuOpen,
    filtered,
    activeIndex,
    capped,
    setActiveIndex,
    syncSlashFromValue,
    closeMenu,
    removePin,
    clearPins,
    pick,
    onMenuKeyDown,
  };
}
