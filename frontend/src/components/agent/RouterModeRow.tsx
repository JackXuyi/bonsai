"use client";

// 云端域路由开关（plan-perception-forced-edge P1）：默认关。
import { useCallback, useEffect, useState } from "react";
import { Button } from "@/components/ui/Button";
import { approvalNote, approvalRow } from "@/components/agent/agentChrome";
import { agentRouterGet, agentRouterSet, humanizeAgentError } from "@/lib/commands";
import { cn } from "@/lib/cn";
import { hintLine } from "@/lib/uiText";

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

  return (
    <div className={approvalRow} data-testid="router-mode-row">
      <span className={hintLine}>云端域路由</span>
      <Button
        variant={enabled ? "secondary" : "ghost"}
        size="sm"
        disabled={!loaded}
        data-testid="router-mode-toggle"
        onClick={() => void persist(!enabled)}
      >
        {enabled ? "已开启" : "默认关闭"}
      </Button>
      <p className={cn(hintLine, approvalNote)} data-testid="router-mode-hint">
        {enabled
          ? "模糊问句可由 Router 补挂记忆/感知并强制检索；行动域仍靠模型点名。"
          : "关时仅走词表强制边；不额外消耗路由轮。"}
      </p>
    </div>
  );
}
