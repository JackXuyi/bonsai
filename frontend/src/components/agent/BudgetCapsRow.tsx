"use client";

// 云端循环预算开关（plan-chat-agent-inline）：默认关；开启后上限固定 32。
import { useCallback, useEffect, useState } from "react";
import { Select } from "@/components/ui/Select";
import { agentBudgetGet, agentBudgetSet, humanizeAgentError } from "@/lib/commands";
import { cn } from "@/lib/cn";
import { hintLine } from "@/lib/uiText";

export interface BudgetCapsRowProps {
  onError?: (msg: string | null) => void;
}

export function BudgetCapsRow({ onError }: BudgetCapsRowProps) {
  const [toolOn, setToolOn] = useState(false);
  const [requestOn, setRequestOn] = useState(false);
  const [toolCap, setToolCap] = useState(32);
  const [requestCap, setRequestCap] = useState(32);
  const [loaded, setLoaded] = useState(false);

  useEffect(() => {
    void agentBudgetGet()
      .then((r) => {
        setToolOn(r.toolCapEnabled);
        setRequestOn(r.requestCapEnabled);
        setToolCap(r.toolCap);
        setRequestCap(r.requestCap);
        setLoaded(true);
      })
      .catch(() => {
        setLoaded(true);
      });
  }, []);

  const persist = useCallback(
    async (nextTool: boolean, nextReq: boolean) => {
      setToolOn(nextTool);
      setRequestOn(nextReq);
      try {
        await agentBudgetSet(nextTool, nextReq);
        onError?.(null);
      } catch (e) {
        setToolOn(!nextTool);
        setRequestOn(!nextReq);
        onError?.(humanizeAgentError(e));
      }
    },
    [onError],
  );

  return (
    <div className="flex flex-col gap-1.5" data-testid="budget-caps-row">
      <span className="text-xs text-ink">云端循环上限</span>
      <div className="flex flex-wrap items-end gap-x-3 gap-y-2">
        <label className="flex min-w-[140px] flex-col gap-1">
          <span className={hintLine}>工具</span>
          <Select
            size="sm"
            aria-label="工具循环上限"
            data-testid="budget-tool-toggle"
            disabled={!loaded}
            value={toolOn ? "on" : "off"}
            onChange={(e) => void persist(e.target.value === "on", requestOn)}
            options={[
              { value: "off", label: "不限制" },
              { value: "on", label: `${toolCap} 次收尾` },
            ]}
          />
        </label>
        <label className="flex min-w-[140px] flex-col gap-1">
          <span className={hintLine}>HTTP</span>
          <Select
            size="sm"
            aria-label="HTTP 循环上限"
            data-testid="budget-request-toggle"
            disabled={!loaded}
            value={requestOn ? "on" : "off"}
            onChange={(e) => void persist(toolOn, e.target.value === "on")}
            options={[
              { value: "off", label: "不限制" },
              { value: "on", label: `${requestCap} 次收尾` },
            ]}
          />
        </label>
      </div>
      <p className={cn(hintLine, "m-0")} data-testid="budget-caps-hint">
        {toolOn || requestOn
          ? `已开启的项按 ${Math.max(toolCap, requestCap)} 强制收尾；未开启的项仍有安全上限 ${toolCap}。`
          : `默认不主动限制；仍有安全上限 ${toolCap}（防失控）。`}
      </p>
    </div>
  );
}