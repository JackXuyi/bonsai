"use client";

// plan-mcp-parity v2 M2：server-initiated roots 确认（与 Ask / elicitation 分离）。
import { useEffect, useRef, useState } from "react";
import { fsPickDirectory, mcpRootsReply } from "@/lib/commands";
import type { McpRootsRequestEvent } from "@/lib/types/agent";
import { useTauriEvent } from "@/lib/tauriListen";
import { toast } from "@/lib/stores/uiStore";
import { Button } from "@/components/ui/Button";
import { Dialog } from "@/components/ui/Dialog";

export const ROOTS_WAIT_SECS = 120;

export interface McpRootsConfirmDialogProps {
  initial?: McpRootsRequestEvent | null;
}

export function McpRootsConfirmDialog({
  initial = null,
}: McpRootsConfirmDialogProps) {
  const [req, setReq] = useState<McpRootsRequestEvent | null>(initial);
  const [selected, setSelected] = useState<string[]>([]);
  const [busy, setBusy] = useState(false);
  const [error, setError] = useState<string | null>(null);
  const [leftSecs, setLeftSecs] = useState(ROOTS_WAIT_SECS);
  const startedAt = useRef(0);

  useTauriEvent<McpRootsRequestEvent>("mcp:roots_request", (payload) => {
    setReq(payload);
    setSelected(payload.suggested ?? []);
    setBusy(false);
    setError(null);
    startedAt.current = Date.now();
    setLeftSecs(payload.waitSecs || ROOTS_WAIT_SECS);
  });

  useEffect(() => {
    if (!initial) return;
    setReq(initial);
    setSelected(initial.suggested ?? []);
    startedAt.current = Date.now();
    setLeftSecs(initial.waitSecs || ROOTS_WAIT_SECS);
  }, [initial]);

  const waitSecs = req?.waitSecs || ROOTS_WAIT_SECS;
  const stale = leftSecs <= 0;

  useEffect(() => {
    if (!req || stale) return;
    const tick = () => {
      const left = Math.max(
        0,
        waitSecs - Math.floor((Date.now() - startedAt.current) / 1000),
      );
      setLeftSecs(left);
    };
    tick();
    const id = window.setInterval(tick, 250);
    return () => window.clearInterval(id);
  }, [req, stale, waitSecs]);

  useEffect(() => {
    if (!req || !stale || busy) return;
    void reply(false);
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, [stale]);

  async function reply(allow: boolean) {
    if (!req || busy) return;
    setBusy(true);
    setError(null);
    try {
      const ok = await mcpRootsReply(
        req.id,
        allow,
        allow ? selected : undefined,
        req.serverId ?? undefined,
      );
      if (!ok) toast("该路径请求已过期");
      setReq(null);
    } catch (e) {
      setError(e instanceof Error ? e.message : String(e));
      setBusy(false);
      return;
    }
    setBusy(false);
  }

  async function addDir() {
    try {
      const path = await fsPickDirectory();
      if (!path) return;
      setSelected((prev) => (prev.includes(path) ? prev : [...prev, path]));
    } catch (e) {
      setError(e instanceof Error ? e.message : String(e));
    }
  }

  if (!req) return null;
  const who = req.serverName ? `「${req.serverName}」` : "MCP";

  return (
    <Dialog
      open
      onClose={() => void reply(false)}
      title={`${who}请求访问目录`}
      titleId="mcp-roots-title"
      description="仅勾选或添加你愿意授权的路径；拒绝则不暴露任何根目录。"
      data-testid="mcp-roots-dialog"
      actions={
        <>
          <Button
            type="button"
            variant="ghost"
            disabled={busy || stale}
            onClick={() => void reply(false)}
            data-testid="mcp-roots-deny"
          >
            拒绝
          </Button>
          <Button
            type="button"
            variant="primary"
            disabled={busy || stale}
            onClick={() => void reply(true)}
            data-testid="mcp-roots-allow"
          >
            授权所选
          </Button>
        </>
      }
    >
      <p className="m-0 mb-2 text-xs text-muted">
        {stale ? "已超时" : `${leftSecs}s 内回答`}
      </p>
      {error ? (
        <p className="m-0 mb-2 text-xs text-danger" data-testid="mcp-roots-error">
          {error}
        </p>
      ) : null}
      <ul className="m-0 mb-2 list-none space-y-1 p-0">
        {selected.length === 0 ? (
          <li className="text-xs text-muted">尚未选择目录</li>
        ) : (
          selected.map((p) => (
            <li
              key={p}
              className="flex items-center justify-between gap-2 rounded-[6px] border border-solid border-line-soft px-2 py-1.5 text-xs"
            >
              <span className="min-w-0 truncate" title={p}>
                {p}
              </span>
              <Button
                type="button"
                variant="ghost"
                size="xs"
                disabled={busy || stale}
                onClick={() =>
                  setSelected((prev) => prev.filter((x) => x !== p))
                }
              >
                移除
              </Button>
            </li>
          ))
        )}
      </ul>
      <Button
        type="button"
        variant="secondary"
        size="sm"
        disabled={busy || stale}
        onClick={() => void addDir()}
        data-testid="mcp-roots-add"
      >
        添加目录…
      </Button>
    </Dialog>
  );
}
