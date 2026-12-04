"use client";

// 全局审批模式：auto | ask（spec-s4/s6）。只影响 read 档；ask/forbidden 档由引擎硬约束。
import { useCallback, useEffect, useState } from "react";
import { Button } from "@/components/ui/Button";
import { approvalNote, approvalRow } from "@/components/agent/agentChrome";
import { agentApprovalGet, agentApprovalSet, humanizeAgentError } from "@/lib/commands";
import { cn } from "@/lib/cn";
import { hintLine } from "@/lib/uiText";

export interface ApprovalModeRowProps {
  /** 切换失败时回调（父卡展示错误）。 */
  onError?: (msg: string | null) => void;
}

export function ApprovalModeRow({ onError }: ApprovalModeRowProps) {
  const [approval, setApproval] = useState<"auto" | "ask">("auto");

  useEffect(() => {
    void agentApprovalGet()
      .then(setApproval)
      .catch(() => setApproval("auto"));
  }, []);

  const switchApproval = useCallback(
    async (next: "auto" | "ask") => {
      setApproval(next);
      try {
        await agentApprovalSet(next);
        onError?.(null);
      } catch (e) {
        setApproval(next === "ask" ? "auto" : "ask");
        onError?.(humanizeAgentError(e));
      }
    },
    [onError],
  );

  return (
    <div className={approvalRow} data-testid="approval-mode-row">
      <span className={hintLine}>只读工具确认</span>
      <Button
        variant={approval === "auto" ? "secondary" : "ghost"}
        size="sm"
        onClick={() => void switchApproval("auto")}
      >
        自动放行
      </Button>
      <Button
        variant={approval === "ask" ? "secondary" : "ghost"}
        size="sm"
        onClick={() => void switchApproval("ask")}
      >
        每次询问
      </Button>
      <p className={cn(hintLine, approvalNote)} data-testid="approval-mode-hint">
        {approval === "ask"
          ? "只读工具也会在聊天里确认；写类工具本来就会询问。1 分钟不回应视为拒绝。"
          : "只读工具直接执行；写类仍强制询问，禁止类永不执行。"}
      </p>
    </div>
  );
}
