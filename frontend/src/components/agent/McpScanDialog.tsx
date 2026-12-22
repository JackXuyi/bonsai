"use client";

import {
  AgentList,
  AgentName,
  AgentRow,
  AgentRowActions,
  AgentRowMain,
} from "@/components/agent/AgentRow";
import { transportBadge } from "@/components/agent/agentChrome";
import { Button } from "@/components/ui/Button";
import { Checkbox } from "@/components/ui/Checkbox";
import { Dialog } from "@/components/ui/Dialog";
import type { DiscoveredServer } from "@/lib/types";
import { hintLine } from "@/lib/uiText";

export function McpScanDialog({
  open,
  onClose,
  rows,
  selected,
  importing,
  scanMsg,
  onToggle,
  onImport,
}: {
  open: boolean;
  onClose: () => void;
  rows: DiscoveredServer[];
  selected: Set<string>;
  importing: boolean;
  scanMsg: string | null;
  onToggle: (signature: string) => void;
  onImport: () => void;
}) {
  return (
    <Dialog
      open={open}
      onClose={onClose}
      title="扫描本机 MCP 配置"
      titleId="mcp-scan-title"
      description="来源：Cursor / Claude / VS Code / Windsurf 等客户端配置，以及应用自带 mcp manifest。导入后默认停用。"
      boxClassName="flex flex-col"
      data-testid="scan-modal"
      actions={
        <>
          <Button variant="ghost" size="sm" onClick={onClose}>
            关闭
          </Button>
          <Button
            variant="primary"
            size="sm"
            loading={importing}
            disabled={selected.size === 0}
            onClick={onImport}
          >
            {importing ? "导入中…" : `导入选中（${selected.size}）`}
          </Button>
        </>
      }
    >
      {rows.length === 0 ? (
        <p className={hintLine}>没扫到任何 MCP 配置。</p>
      ) : (
        <AgentList>
          {rows.map((r) => (
            <AgentRow key={r.signature} data-testid="scan-row">
              <AgentRowMain>
                <Checkbox
                  aria-label={`选择 ${r.name}`}
                  disabled={r.imported}
                  checked={selected.has(r.signature)}
                  onCheckedChange={() => onToggle(r.signature)}
                />
                <span className={transportBadge} data-transport={r.transport}>
                  {r.transport}
                </span>
                <AgentName>{r.name}</AgentName>
                <span className={hintLine}>
                  {r.source}
                  {r.imported ? " · 已导入" : ""}
                </span>
              </AgentRowMain>
              <AgentRowActions>
                <span className={hintLine}>
                  {r.transport === "stdio" ? r.command : r.url}
                </span>
              </AgentRowActions>
            </AgentRow>
          ))}
        </AgentList>
      )}
      {scanMsg ? <p className={hintLine}>{scanMsg}</p> : null}
    </Dialog>
  );
}
