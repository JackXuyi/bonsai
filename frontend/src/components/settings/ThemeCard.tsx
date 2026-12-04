"use client";

// 设置 · 外观主题色（plan-presence-im v2/v4）。
import { useEffect, useState } from "react";
import { Button } from "@/components/ui/Button";
import { THEMES, applyTheme, readStoredThemeId, type ThemeId } from "@/lib/theme";
import { cn } from "@/lib/cn";
import { cardTitle, hintLine } from "@/lib/uiText";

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
      className={`card theme-card${embedded ? " settings-embed" : ""}`}
      data-testid="theme-card"
    >
      <h3 className={cardTitle}>主题色</h3>
      <p className={hintLine}>换个配色氛围，表情图片不会变。</p>

      <div
        className="flex flex-wrap gap-2 mt-2.5"
        role="radiogroup"
        aria-label="主题色"
      >
        {THEMES.map((t) => {
          const on = id === t.id;
          return (
            <Button
              key={t.id}
              type="button"
              role="radio"
              aria-checked={on}
              size="sm"
              variant={on ? "secondary" : "ghost"}
              data-testid={`theme-${t.id}`}
              className={cn(on && "border-accent")}
              onClick={() => pick(t.id)}
            >
              <span
                className="w-3.5 h-3.5 rounded-full flex-none border border-line"
                style={{ background: t.swatch }}
                aria-hidden="true"
              />
              <span className="leading-none">{t.label}</span>
            </Button>
          );
        })}
      </div>
    </div>
  );
}

function DEFAULT_SAFE(): ThemeId {
  return readStoredThemeId();
}
