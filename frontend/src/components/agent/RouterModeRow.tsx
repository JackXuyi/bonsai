"use client";

// 云端域路由开关（plan-perception-forced-edge P1）：默认关。
import { useCallback, useEffect, useState } from "react";
import { cn } from "@/lib/cn";
import { hintLine } from "@/lib/uiText";
import { Toggle } from "@/components/ui/Toggle";
import { agentRouterGet, agentRouterSet, humanizeAgentError } from "@/lib/commands";

export interface RouterModeRowProps {
  onError?: (msg: string | null) => void;
}

export function RouterModeRow({ onError }: RouterModeRowProps) {
  const [enabled, setEnabled] = useState(false);
  const [loaded, setLoaded] = useState(false);

  useEffect(() => {
    void agentRouterGet()
      .then((v) => {
        setEnabled(v);
        setLoaded(true);
      })
      .catch(() => setLoaded(true));
  }, []);

  const persist = useCallback(
    async (next: boolean) => {
      setEnabled(next);
      try {
        await agentRouterSet(next);
        onError?.(null);
      } catch (e) {
        setEnabled(!next);
        onError?.(humanizeAgentError(e));
      }
    },
    [onError],
  );

  // Toggle 自带 label，不走 PolicyControlRow，避免重复标签。
  return (
    <div className="flex flex-col gap-1.5" data-testid="router-mode-row">
      <Toggle
        checked={enabled}
        disabled={!loaded}
        label="云端域路由"
        data-testid="router-mode-toggle"
        onCheckedChange={(c) => void persist(c)}
      />
      <p className={cn(hintLine, "m-0")} data-testid="router-mode-hint">
        {enabled
          ? "模糊问句可由 Router 补挂记忆/感知并强制检索；行动域仍靠模型点名。"
          : "关时仅走词表强制边；不额外消耗路由轮。"}
      </p>
    </div>
  );
}
