"use client";

// 设置 · 形象：可配置称呼（plan-presence-im v4）。
import { useEffect, useState } from "react";
import { PolicyControlRow } from "@/components/agent/PolicyControlRow";
import { Button } from "@/components/ui/Button";
import { Input } from "@/components/ui/Input";
import { InlineAlert } from "@/components/ui/InlineAlert";
import { cn } from "@/lib/cn";
import { usePersonaStore } from "@/lib/stores/personaStore";
import { useUiStore } from "@/lib/stores/uiStore";
import { uiCard, cardTitle } from "@/lib/uiText";

export function PersonaNameField({
  embedded = false,
}: {
  /** 置于 SettingsPanel 内时隐藏重复标题 */
  embedded?: boolean;
} = {}) {
  const name = usePersonaStore((s) => s.name);
  const error = usePersonaStore((s) => s.error);
  const ensureLoaded = usePersonaStore((s) => s.ensureLoaded);
  const setName = usePersonaStore((s) => s.setName);
  const [draft, setDraft] = useState(name);
  const [busy, setBusy] = useState(false);

  useEffect(() => {
    ensureLoaded();
  }, [ensureLoaded]);

  useEffect(() => {
    setDraft(name);
  }, [name]);

  async function save() {
    if (busy) return;
    const next = draft.trim();
    if (next === name) return;
    setBusy(true);
    try {
      await setName(next);
      useUiStore.getState().pushToast(`称呼已改为「${next}」`);
    } catch {
      // error 已写入 store
    } finally {
      setBusy(false);
    }
  }

  return (
    <div
      className={cn(uiCard, "persona-name-card", embedded && "settings-embed")}
      data-testid="persona-name-field"
    >
      {embedded ? null : <h3 className={cardTitle}>称呼</h3>}
      <PolicyControlRow
        className={embedded ? undefined : "mt-1"}
        label="称呼"
        hint="它会用这个名字跟你打招呼（1–12 个字）。"
      >
        <div className="flex items-center justify-end gap-2">
          <Input
            size="md"
            className="!w-[min(100%,12rem)]"
            data-testid="persona-name-input"
            value={draft}
            maxLength={12}
            disabled={busy}
            onChange={(e) => setDraft(e.target.value)}
            onKeyDown={(e) => {
              if (e.key === "Enter") void save();
            }}
            aria-label="称呼"
          />
          <Button
            variant="secondary"
            size="md"
            data-testid="persona-name-save"
            loading={busy}
            disabled={busy || draft.trim() === name || !draft.trim()}
            onClick={() => void save()}
          >
            保存
          </Button>
        </div>
      </PolicyControlRow>
      <InlineAlert className="mt-2">{error}</InlineAlert>
    </div>
  );
}
