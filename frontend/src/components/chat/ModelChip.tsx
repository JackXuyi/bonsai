"use client";

// Composer 内模型短名 + 切换菜单（plan-chat-first-ui v2 Q3）。
import { useEffect, useRef, useState } from "react";
import { useRouter } from "next/navigation";
import { cn } from "@/lib/cn";
import { requestCloudActivate } from "@/lib/cloudOptin";
import { useLlmStore } from "@/lib/stores/llmStore";
import { modelShortLabel } from "@/lib/modelLabel";
import { settingsHref } from "@/lib/settingsSections";

export function ModelChip() {
  const router = useRouter();
  const loaded = useLlmStore((s) => s.loaded);
  const provider = useLlmStore((s) => s.provider);
  const activeId = useLlmStore((s) => s.activeId);
  const localModel = useLlmStore((s) => s.localModel);
  const installed = useLlmStore((s) => s.installed);
  const cloudEntries = useLlmStore((s) => s.cloudEntries);
  const testingId = useLlmStore((s) => s.testingId);
  const activateId = useLlmStore((s) => s.activateId);
  const [open, setOpen] = useState(false);
  const rootRef = useRef<HTMLDivElement>(null);

  const label = modelShortLabel(
    loaded,
    provider,
    localModel,
    activeId,
    cloudEntries
  );
  const busy = !!testingId;

  useEffect(() => {
    if (!open) return;
    const onDoc = (e: MouseEvent) => {
      if (!rootRef.current?.contains(e.target as Node)) setOpen(false);
    };
    const onKey = (e: KeyboardEvent) => {
      if (e.key === "Escape") setOpen(false);
    };
    document.addEventListener("mousedown", onDoc);
    document.addEventListener("keydown", onKey);
    return () => {
      document.removeEventListener("mousedown", onDoc);
      document.removeEventListener("keydown", onKey);
    };
  }, [open]);

  async function pick(id: string) {
    setOpen(false);
    if (id === activeId || busy) return;
    if (id.startsWith("cloud:")) {
      requestCloudActivate(id.slice("cloud:".length));
      return;
    }
    await activateId(id);
  }

  const itemClass =
    "block w-full cursor-pointer rounded-[8px] border-0 bg-transparent px-[9px] py-1.5 text-left font-[inherit] font-normal text-[12px] leading-normal hover:bg-accent-wash";

  return (
    <div className="relative flex-none" ref={rootRef}>
      <button
        type="button"
        className="inline-flex max-w-[140px] cursor-pointer items-center gap-1 whitespace-nowrap rounded-[9px] border-0 bg-transparent px-2 py-[5px] font-[inherit] font-normal text-[11.5px] leading-normal text-muted transition-[color,background] duration-[0.16s] ease-[ease] hover:enabled:bg-accent-wash hover:enabled:text-ink disabled:cursor-default disabled:opacity-[0.65] motion-reduce:transition-none"
        aria-label="切换模型"
        aria-expanded={open}
        aria-haspopup="menu"
        disabled={busy}
        title={busy ? "正在切换…" : "切换模型"}
        onClick={() => setOpen((v) => !v)}
      >
        <span className="overflow-hidden text-ellipsis whitespace-nowrap">
          {busy ? "切换中…" : label}
        </span>
        <svg
          viewBox="0 0 12 12"
          aria-hidden="true"
          className="w-[11px] h-[11px] flex-none fill-none stroke-current stroke-[1.7] [stroke-linecap:round] [stroke-linejoin:round]"
        >
          <polyline points="2 4 6 8 10 4" />
        </svg>
      </button>
      {open ? (
        <div
          className="absolute bottom-[calc(100%+8px)] right-0 z-40 max-h-60 min-w-[176px] max-w-[260px] overflow-y-auto rounded-[12px] border border-solid border-line bg-card p-[5px] shadow-2"
          role="menu"
        >
          {installed.map((m) => {
            const id = `ollama:${m.name}`;
            return (
              <button
                key={id}
                type="button"
                role="menuitemradio"
                aria-checked={activeId === id}
                className={cn(
                  itemClass,
                  activeId === id ? "font-semibold text-accent-ink" : "text-ink"
                )}
                onClick={() => void pick(id)}
              >
                {m.name}
              </button>
            );
          })}
          {cloudEntries.map((e) => {
            const id = `cloud:${e.id}`;
            return (
              <button
                key={id}
                type="button"
                role="menuitemradio"
                aria-checked={activeId === id}
                className={cn(
                  itemClass,
                  activeId === id ? "font-semibold text-accent-ink" : "text-ink"
                )}
                onClick={() => void pick(id)}
              >
                云端 · {e.name}
              </button>
            );
          })}
          {installed.length > 0 || cloudEntries.length > 0 ? (
            <div
              className="h-px mx-1.5 my-1 bg-line-soft"
              role="separator"
            />
          ) : null}
          <button
            type="button"
            role="menuitem"
            className={cn(itemClass, "text-muted")}
            onClick={() => {
              setOpen(false);
              router.push(settingsHref("model"));
            }}
          >
            管理模型…
          </button>
        </div>
      ) : null}
    </div>
  );
}
