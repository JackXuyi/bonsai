"use client";

// 设置 · 外观主题色（plan-presence-im v2/v4）。
import { useEffect, useState } from "react";
import { Segmented } from "@/components/ui/Segmented";
import { cn } from "@/lib/cn";
import { THEMES, applyTheme, readStoredThemeId, type ThemeId } from "@/lib/theme";
import { uiCard, cardTitle, hintLine } from "@/lib/uiText";

export function ThemeCard({
  embedded = false,
}: {
  embedded?: boolean;
} = {}) {
  const [id, setId] = useState<ThemeId>(DEFAULT_SAFE);

  useEffect(() => {
    const cur = readStoredThemeId();
    setId(cur);
    applyTheme(cur);
  }, []);

  function pick(next: ThemeId) {
    setId(next);
    applyTheme(next);
  }

  return (
    <div
      className={cn(uiCard, "theme-card", embedded && "settings-embed")}
      data-testid="theme-card"
    >
      <h3 className={cardTitle}>主题色</h3>
      <p className={hintLine}>换个配色氛围，表情图片不会变。</p>

      <Segmented
        className="mt-2.5"
        aria-label="主题色"
        size="md"
        value={id}
        onChange={pick}
        options={THEMES.map((t) => ({
          value: t.id,
          testId: `theme-${t.id}`,
          label: (
            <>
              <span
                className="w-3.5 h-3.5 rounded-[2px] flex-none border border-line"
                style={{ background: t.swatch }}
                aria-hidden="true"
              />
              <span className="leading-none">{t.label}</span>
            </>
          ),
        }))}
      />
    </div>
  );
}

function DEFAULT_SAFE(): ThemeId {
  return readStoredThemeId();
}
