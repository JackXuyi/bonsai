"use client";

// 云端循环预算开关（plan-chat-agent-inline）：默认关；开启后上限固定 32。
import { useCallback, useEffect, useState } from "react";
import { Toggle } from "@/components/ui/Toggle";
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
      <div className="flex flex-wrap items-center gap-x-4 gap-y-2">
        <Toggle
          checked={toolOn}
          disabled={!loaded}
          label={`工具 ${toolCap} 次`}
          data-testid="budget-tool-toggle"
          onCheckedChange={(c) => void persist(c, requestOn)}
        />
        <Toggle
          checked={requestOn}
          disabled={!loaded}
          label={`HTTP ${requestCap} 次`}
          data-testid="budget-request-toggle"
          onCheckedChange={(c) => void persist(toolOn, c)}
        />
      </div>
      <p className={cn(hintLine, "m-0")} data-testid="budget-caps-hint">
        {toolOn || requestOn
          ? `已开启的项按 ${Math.max(toolCap, requestCap)} 强制收尾；未开启的项仍有安全上限 ${toolCap}。`
          : `默认不主动限制；仍有安全上限 ${toolCap}（防失控）。`}
      </p>
    </div>
  );
}
