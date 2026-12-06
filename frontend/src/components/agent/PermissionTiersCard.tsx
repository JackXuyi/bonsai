"use client";

// 工具策略块（roadmap P4-2）：预设 + 图例 + Ask / 预算 / Router。
// 档位一览见 PermissionAccessCatalog；档位权威在 Rust，不可改写。
import { useEffect, useState } from "react";
import { ApprovalModeRow } from "@/components/agent/ApprovalModeRow";
import { BudgetCapsRow } from "@/components/agent/BudgetCapsRow";
import { RouterModeRow } from "@/components/agent/RouterModeRow";
import { ToolAccessBadge } from "@/components/agent/ToolAccessBadge";
import { InlineAlert } from "@/components/ui/InlineAlert";
import { Select } from "@/components/ui/Select";
import { humanizeAgentError, sessionSetPreset } from "@/lib/commands";
import { presetChoices } from "@/lib/sessionPolicy";
import { useSessionStore } from "@/lib/stores/sessionStore";
import {
  TOOL_ACCESS_HINT,
  TOOL_ACCESS_LABEL,
  TOOL_ACCESS_ORDER,
} from "@/lib/toolAccess";
import { cn } from "@/lib/cn";
import { hintLine } from "@/lib/uiText";

export function PermissionTiersCard() {
  const [error, setError] = useState<string | null>(null);
  const [legendOpen, setLegendOpen] = useState(false);
  const sessionId = useSessionStore((s) => s.currentId);
  const sessions = useSessionStore((s) => s.list);
  const loadSessions = useSessionStore((s) => s.load);
  const preset = sessions.find((s) => s.id === sessionId)?.toolPreset || "standard";
  const presetValue = preset === "read_only" ? "read_only" : "standard";

  useEffect(() => {
    void loadSessions();
  }, [loadSessions]);

  return (
    <div
      className="flex flex-col gap-4 px-4 py-3"
      data-testid="permission-tiers-card"
    >
      <div className="flex flex-col gap-1.5">
        <label className="text-xs text-ink" htmlFor="session-tool-preset">
          本会话工具预设
        </label>
        <div className="max-w-[220px]">
          <Select
            id="session-tool-preset"
            size="sm"
            aria-label="本会话工具预设"
            value={presetValue}
            onChange={(e) => {
              const next =
                e.target.value === "read_only" ? "read_only" : "standard";
              void sessionSetPreset(sessionId, next)
                .then(() => loadSessions())
                .catch((err) => setError(humanizeAgentError(err)));
            }}
            options={presetChoices().map((choice) => ({
              value: choice.id,
              label: choice.label,
            }))}
          />
        </div>
        <p className={cn(hintLine, "m-0")}>
          与对话「问 / 想 / 做」同步：只读≈问，标准≈做。细粒度计划模式请用输入框切换。
        </p>
      </div>

      <div data-testid="access-tier-legend">
        <div className="flex flex-wrap items-center gap-x-3 gap-y-1.5">
          {TOOL_ACCESS_ORDER.map((tier) => (
            <span
              key={tier}
              className="inline-flex items-center gap-1.5"
              title={TOOL_ACCESS_HINT[tier]}
            >
              <ToolAccessBadge access={tier} />
              <span className="text-xs text-muted">{TOOL_ACCESS_LABEL[tier]}</span>
            </span>
          ))}
          <button
            type="button"
            className="border-0 bg-transparent p-0 text-xs text-accent cursor-pointer underline-offset-2 hover:underline"
            onClick={() => setLegendOpen((v) => !v)}
          >
            {legendOpen ? "收起说明" : "说明"}
          </button>
        </div>
        {legendOpen ? (
          <ul className="m-0 mt-2 list-none space-y-1 p-0">
            {TOOL_ACCESS_ORDER.map((tier) => (
              <li key={tier} className={cn(hintLine, "m-0")}>
                {TOOL_ACCESS_LABEL[tier]} · {TOOL_ACCESS_HINT[tier]}
              </li>
            ))}
          </ul>
        ) : (
          <p className={cn(hintLine, "m-0 mt-1.5")}>
            档位由引擎声明：只读直行、写操作询问、危险禁止。不可在此改写。
          </p>
        )}
      </div>

      <InlineAlert>{error}</InlineAlert>

      <div className="flex flex-col gap-3 border-t border-solid border-line-soft pt-3">
        <ApprovalModeRow onError={setError} />
        <BudgetCapsRow onError={setError} />
        <RouterModeRow onError={setError} />
      </div>
    </div>
  );
}
