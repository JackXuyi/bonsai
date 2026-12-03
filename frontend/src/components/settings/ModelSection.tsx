"use client";

// 设置页模型区（spec-m1 本地 / spec-m2 云端）：顶部「本地 | 云端」段选，
// 各自 pane 独立渲染（不用 hidden —— display:flex 会压掉 [hidden]）。
// 底部 Auto 开关：后台任务钉本地（plan-structured-routing T5）。
import { useRef, type KeyboardEvent } from "react";
import { useModels } from "@/hooks/useModels";
import { useLlmStore } from "@/lib/stores/llmStore";
import { CloudSection } from "./CloudSection";
import { LocalModelPane } from "./LocalModelPane";

type ModelTab = "local" | "cloud";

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
    <div className={`card${embedded ? " settings-embed" : ""}`}>
      <div className="card-head">
        {embedded ? null : <span className="card-title">模型</span>}
        <span className="card-sub">
          {provider === "cloud" ? "云端生效中 · 点卡片切换" : "点卡片即切换 · 即时生效"}
        </span>
      </div>

      <div className="ptabs" role="tablist" aria-label="模型来源">
        <button
          ref={localTabRef}
          type="button"
          role="tab"
          id="settings-model-tab-local"
          aria-controls="settings-model-panel-local"
          aria-selected={tab === "local"}
          tabIndex={tab === "local" ? 0 : -1}
          className={tab === "local" ? "on" : ""}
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
          className={tab === "cloud" ? "on" : ""}
          onClick={() => setTab("cloud")}
          onKeyDown={(e) => onTabKeyDown(e, "cloud")}
        >
          云端
        </button>
      </div>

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

      <div className="routing-row" data-testid="routing-toggle">
        <label className="tgl" title="后台任务只用本地模型">
          <span className="master-label">后台任务只用本地模型</span>
          <input
            type="checkbox"
            checked={backgroundLocalOnly}
            onChange={(e) => void setBackgroundLocalOnly(e.target.checked)}
          />
          <span className="track">
            <span className="knob" />
          </span>
        </label>
        <p className="hint-line routing-hint">
          开启后，夜间记忆整理、总结与周报只在你的电脑上运行；对话仍按上方选择。
        </p>
      </div>
    </div>
  );
}
