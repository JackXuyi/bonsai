"use client";

// 设置页模型区（spec-m1 本地 / spec-m2 云端）：顶部「本地 | 云端」段选，
// 各自 pane 独立渲染（不用 hidden —— display:flex 会压掉 [hidden]）。
// 底部 Auto 开关：后台任务钉本地（plan-structured-routing T5）。
import { useRef, type KeyboardEvent } from "react";
import { CardHead } from "@/components/ui/CardHead";
import { Toggle } from "@/components/ui/Toggle";
import { useModels } from "@/hooks/useModels";
import { useLlmStore } from "@/lib/stores/llmStore";
import { CloudSection } from "./CloudSection";
import { LocalModelPane } from "./LocalModelPane";
import { cn } from "@/lib/cn";
import { uiCard, hintLine } from "@/lib/uiText";
import { routingHint, routingRow } from "./settingsClasses";

type ModelTab = "local" | "cloud";

function sourceTabClass(selected: boolean): string {
  return cn(
    "flex-1 min-h-touch cursor-pointer rounded-[8px] border px-0 py-[5px] font-[inherit] text-[13px] leading-[inherit] transition-[background,color,border-color,box-shadow] duration-150 hover:text-ink focus-visible:outline-none focus-visible:shadow-focus",
    selected
      ? "border-[rgba(76,140,43,0.28)] bg-card font-[650] text-ink shadow-[0_1px_3px_rgba(40,36,24,0.1)]"
      : "border-transparent bg-transparent text-muted"
  );
}

export function ModelSection({
  embedded = false,
}: {
  embedded?: boolean;
} = {}) {
  useModels();
  const tab = useLlmStore((s) => s.modelTab);
  const setTab = useLlmStore((s) => s.setModelTab);
  const provider = useLlmStore((s) => s.provider);
  const backgroundLocalOnly = useLlmStore((s) => s.backgroundLocalOnly);
  const setBackgroundLocalOnly = useLlmStore((s) => s.setBackgroundLocalOnly);
  const localTabRef = useRef<HTMLButtonElement>(null);
  const cloudTabRef = useRef<HTMLButtonElement>(null);

  function focusTab(next: ModelTab) {
    setTab(next);
    queueMicrotask(() => {
      (next === "local" ? localTabRef : cloudTabRef).current?.focus();
    });
  }

  function onTabKeyDown(e: KeyboardEvent<HTMLButtonElement>, current: ModelTab) {
    if (e.key !== "ArrowRight" && e.key !== "ArrowLeft" && e.key !== "Home" && e.key !== "End") {
      return;
    }
    e.preventDefault();
    if (e.key === "Home") {
      focusTab("local");
      return;
    }
    if (e.key === "End") {
      focusTab("cloud");
      return;
    }
    focusTab(current === "local" ? "cloud" : "local");
  }

  return (
    <div className={cn(uiCard, embedded && "settings-embed")}>
      <CardHead title={embedded ? null : "模型"} sub="点卡片切换 · 即时生效" />

      <div
        className="flex gap-[3px] p-[3px] rounded-sm border border-line-soft bg-bg-sunk"
        role="tablist"
        aria-label="模型来源"
      >
        <button
          ref={localTabRef}
          type="button"
          role="tab"
          id="settings-model-tab-local"
          aria-controls="settings-model-panel-local"
          aria-selected={tab === "local"}
          tabIndex={tab === "local" ? 0 : -1}
          className={sourceTabClass(tab === "local")}
          onClick={() => setTab("local")}
          onKeyDown={(e) => onTabKeyDown(e, "local")}
        >
          本地
        </button>
        <button
          ref={cloudTabRef}
          type="button"
          role="tab"
          id="settings-model-tab-cloud"
          aria-controls="settings-model-panel-cloud"
          aria-selected={tab === "cloud"}
          tabIndex={tab === "cloud" ? 0 : -1}
          className={sourceTabClass(tab === "cloud")}
          onClick={() => setTab("cloud")}
          onKeyDown={(e) => onTabKeyDown(e, "cloud")}
        >
          云端
        </button>
      </div>

      <p
        className="inline-flex items-center gap-1 mt-[2px] mb-1 px-2 py-[3px] text-[11px] font-semibold leading-[1.35] text-accent-ink rounded-pill bg-accent-wash"
        data-testid="model-active-chip"
      >
        对话生效：{provider === "cloud" ? "云端" : "本地"}
      </p>

      {tab === "local" ? (
        <div
          role="tabpanel"
          id="settings-model-panel-local"
          aria-labelledby="settings-model-tab-local"
        >
          <LocalModelPane />
        </div>
      ) : (
        <div
          role="tabpanel"
          id="settings-model-panel-cloud"
          aria-labelledby="settings-model-tab-cloud"
        >
          <CloudSection />
        </div>
      )}

      <div className={routingRow} data-testid="routing-toggle">
        <Toggle
          title="后台任务只用本地模型"
          label="后台任务只用本地模型"
          checked={backgroundLocalOnly}
          onCheckedChange={(next) => void setBackgroundLocalOnly(next)}
        />
        <p className={cn(hintLine, routingHint)}>
          与上方对话来源独立。开启后，夜间记忆整理、总结与周报只在本机运行。
        </p>
      </div>
    </div>
  );
}
