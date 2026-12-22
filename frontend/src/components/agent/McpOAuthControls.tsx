"use client";

import { useCallback, useEffect, useState } from "react";
import { IconButton } from "@/components/ui/IconButton";
import {
  humanizeAgentError,
  mcpOauthLogin,
  mcpOauthLogout,
  mcpOauthStatus,
} from "@/lib/commands";
import type { McpOAuthStatus, McpOAuthStatusEvent, McpServerRow } from "@/lib/types";
import { useTauriEvent } from "@/lib/tauriListen";
import { hintLine } from "@/lib/uiText";

export interface McpOAuthControlsProps {
  row: McpServerRow;
  onChanged?: () => void;
}

function label(status: string): string {
  switch (status) {
    case "logged_in":
      return "已登录";
    case "expired":
      return "令牌过期";
    case "logging_in":
      return "登录中…";
    case "error":
      return "登录失败";
    default:
      return "未登录";
  }
}

/** HTTP/SSE 行内 OAuth：登录 / 退出；secret 不下发。 */
export function McpOAuthControls({ row, onChanged }: McpOAuthControlsProps) {
  const remote = row.transport === "http" || row.transport === "sse";
  const [status, setStatus] = useState<McpOAuthStatus | null>(null);
  const [busy, setBusy] = useState(false);
  const [error, setError] = useState<string | null>(null);

  const reload = useCallback(async () => {
    if (!remote) return;
    try {
      setStatus(await mcpOauthStatus(row.id));
    } catch {
      setStatus(null);
    }
  }, [remote, row.id]);

  useEffect(() => {
    void reload();
  }, [reload, row.oauthStatus]);

  useTauriEvent<McpOAuthStatusEvent>("mcp:oauth_status", (ev) => {
    if (ev.serverId !== row.id) return;
    setStatus((prev) => ({
      serverId: row.id,
      status: ev.status,
      scope: ev.detail ?? prev?.scope ?? row.oauthScopes ?? null,
      clientId: prev?.clientId ?? row.oauthClientId ?? null,
    }));
  });

  if (!remote) return null;

  const st = status?.status ?? row.oauthStatus ?? "none";
  const canLogin = !!row.oauthClientId?.trim();

  return (
    <div className="mt-1 flex flex-wrap items-center gap-1.5" data-testid={`mcp-oauth-${row.id}`}>
      <span className={hintLine}>{label(st)}</span>
      {status?.scope || row.oauthScopes ? (
        <span className={hintLine} title="OAuth scopes">
          scope: {status?.scope || row.oauthScopes}
        </span>
      ) : null}
      <IconButton
        label="登录"
        icon="key"
        variant="secondary"
        size="xs"
        loading={busy || st === "logging_in"}
        disabled={!canLogin || busy}
        title={canLogin ? "系统浏览器登录（PKCE）" : "请先在编辑里填写 CLIENT_ID"}
        onClick={() => {
          void (async () => {
            setBusy(true);
            setError(null);
            try {
              setStatus(await mcpOauthLogin(row.id));
              onChanged?.();
            } catch (e) {
              setError(humanizeAgentError(e));
            } finally {
              setBusy(false);
            }
          })();
        }}
      />
      <IconButton
        label="退出"
        icon="logout"
        size="xs"
        disabled={st === "none" || busy}
        onClick={() => {
          void (async () => {
            setBusy(true);
            setError(null);
            try {
              await mcpOauthLogout(row.id);
              setStatus({
                serverId: row.id,
                status: "none",
                scope: null,
                clientId: row.oauthClientId ?? null,
              });
              onChanged?.();
            } catch (e) {
              setError(humanizeAgentError(e));
            } finally {
              setBusy(false);
            }
          })();
        }}
      />
      {error ? <span className={`${hintLine} text-danger`}>{error}</span> : null}
    </div>
  );
}
