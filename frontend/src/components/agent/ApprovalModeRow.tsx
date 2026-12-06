"use client";

// 全局审批模式：auto | ask（spec-s4/s6）。只影响 read 档；ask/forbidden 档由引擎硬约束。
import { useCallback, useEffect, useState } from "react";
import { Select } from "@/components/ui/Select";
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
    <div className="flex flex-col gap-1.5" data-testid="approval-mode-row">
      <label className="text-xs text-ink" htmlFor="approval-mode-select">
        只读工具确认
      </label>
      <div className="max-w-[220px]">
        <Select
          id="approval-mode-select"
          size="sm"
          aria-label="只读工具确认"
          value={approval}
          onChange={(e) =>
            void switchApproval(e.target.value === "ask" ? "ask" : "auto")
          }
          options={[
            { value: "auto", label: "自动放行" },
            { value: "ask", label: "每次询问" },
          ]}
        />
      </div>
      <p className={cn(hintLine, "m-0")} data-testid="approval-mode-hint">
        {approval === "ask"
          ? "只读工具也会在聊天里确认；写类工具本来就会询问。1 分钟不回应视为拒绝。"
          : "只读工具直接执行；写类仍强制询问，禁止类永不执行。"}
      </p>
    </div>
  );
}
