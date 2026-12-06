"use client";

// 工具档位一览（只读）：内置分组 + 已启用 MCP。
import Link from "next/link";
import { useCallback, useEffect, useState } from "react";
import { auditLink } from "@/components/agent/agentChrome";
import { BuiltinAccessList } from "@/components/agent/BuiltinAccessList";
import { McpAccessList } from "@/components/agent/McpAccessList";
import { InlineAlert } from "@/components/ui/InlineAlert";
import {
  builtinToolsList,
  humanizeAgentError,
  mcpServerList,
} from "@/lib/commands";
import { settingsHref } from "@/lib/settingsSections";
import type { McpServerRow, ToolDescriptor } from "@/lib/types";
import { cn } from "@/lib/cn";
import { hintLine } from "@/lib/uiText";

export function PermissionAccessCatalog() {
  const [builtins, setBuiltins] = useState<ToolDescriptor[]>([]);
  const [mcpRows, setMcpRows] = useState<McpServerRow[]>([]);
  const [error, setError] = useState<string | null>(null);

  const refreshMcp = useCallback(async () => {
    try {
      setMcpRows(await mcpServerList());
    } catch (e) {
      setMcpRows([]);
      setError(humanizeAgentError(e));
    }
  }, []);

  useEffect(() => {
    void builtinToolsList()
      .then(setBuiltins)
      .catch((e) => {
        setBuiltins([]);
        setError(humanizeAgentError(e));
      });
    void refreshMcp();
  }, [refreshMcp]);

  const enabledMcp = mcpRows.filter((r) => r.enabled);

  return (
    <div className="flex flex-col gap-4" data-testid="permission-access-catalog">
      <InlineAlert>{error}</InlineAlert>
      <BuiltinAccessList builtins={builtins} />
      <McpAccessList enabledMcp={enabledMcp} />
      <p className={cn(hintLine, "m-0")}>
        MCP 工具默认「只读」；写类若未声明更高档，仍受「只读工具确认」约束。完整调用留痕见{" "}
        <Link href={settingsHref("audit")} className={auditLink}>
          设置 · 工具审计
        </Link>
        。
      </p>
    </div>
  );
}
