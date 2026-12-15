"use client";

// Composer「⋯」按需菜单：运行模式 + 技能 + MCP 工具（对话页静默态减负）。
import { runModeChoices, type RunMode } from "@/lib/sessionPolicy";
import {
  composerMoreItem,
  composerMoreMenu,
  composerMoreSeg,
  composerRunModeBtn,
  composerToolSlash,
} from "./composerClasses";

export interface ComposerMoreMenuProps {
  open: boolean;
  runMode: RunMode;
  chatBusy: boolean;
  slashOpen: boolean;
  toolsOpen: boolean;
  onSetRunMode: (mode: RunMode) => void;
  onSkill: () => void;
  onTools: () => void;
}

export function ComposerMoreMenu({
  open,
  runMode,
  chatBusy,
  slashOpen,
  toolsOpen,
  onSetRunMode,
  onSkill,
  onTools,
}: ComposerMoreMenuProps) {
  if (!open) return null;

  return (
    <div className={composerMoreMenu} role="menu" aria-label="更多输入选项">
      <div
        className={composerMoreSeg}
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
            onClick={() => onSetRunMode(choice.id)}
          >
            {choice.label}
          </button>
        ))}
      </div>
      <button
        type="button"
        role="menuitem"
        className={composerMoreItem(slashOpen)}
        aria-label="选择技能"
        title="选择本轮技能（/）"
        onClick={onSkill}
      >
        <span className={composerToolSlash} aria-hidden="true">
          /
        </span>
        <span>技能</span>
      </button>
      <button
        type="button"
        role="menuitem"
        className={composerMoreItem(toolsOpen)}
        aria-label="可用 MCP 工具"
        title="查看已启用的 MCP 工具"
        data-testid="composer-mcp-tools"
        onClick={onTools}
      >
        <span>工具</span>
      </button>
    </div>
  );
}
