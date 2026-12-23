"use client";

import { useEffect, useState } from "react";
import { McpToolCachePanel } from "@/components/agent/McpToolCachePanel";
import { Button } from "@/components/ui/Button";
import { Dialog } from "@/components/ui/Dialog";
import { Field } from "@/components/ui/Field";
import { InlineAlert } from "@/components/ui/InlineAlert";
import { Input } from "@/components/ui/Input";
import {
  humanizeAgentError,
  mcpServerSave,
  mcpServerTest,
  mcpServerTools,
} from "@/lib/commands";
import type { McpServerRow, ToolDescriptor } from "@/lib/types";
import { hintLine } from "@/lib/uiText";

export function McpFormModal({
  row,
  onClose,
  onSaved,
  onTested,
}: {
  row: McpServerRow | null;
  onClose: () => void;
  onSaved: () => Promise<void>;
  onTested?: (id: string) => Promise<void> | void;
}) {
  const [name, setName] = useState(row?.name ?? "");
  const [transport, setTransport] = useState<"stdio" | "http" | "sse">(
    row?.transport === "sse" ? "sse" : row?.transport === "http" ? "http" : "stdio"
  );
  const [command, setCommand] = useState(row?.command ?? "");
  const [args, setArgs] = useState(row?.args.join(" ") ?? "");
  const [url, setUrl] = useState(row?.url ?? "");
  const [auth, setAuth] = useState(
    row?.headers.find(([k]) => k.toLowerCase() === "authorization")?.[1] ?? ""
  );
  const [oauthClientId, setOauthClientId] = useState(row?.oauthClientId ?? "");
  const [oauthScopes, setOauthScopes] = useState(row?.oauthScopes ?? "");
  const [oauthSecret, setOauthSecret] = useState("");
  const [envFile, setEnvFile] = useState(row?.envFile ?? "");
  const [envValues, setEnvValues] = useState<Record<string, string>>(() =>
    Object.fromEntries((row?.env ?? []).map(([k, v]) => [k, v.includes("•") ? "" : v])),
  );
  const [error, setError] = useState<string | null>(null);
  const [saving, setSaving] = useState(false);
  const [testing, setTesting] = useState(false);
  const [testError, setTestError] = useState<string | null>(null);
  const [testCount, setTestCount] = useState<number | null>(null);
  const [tools, setTools] = useState<ToolDescriptor[] | undefined>(undefined);
  const [toolsLoading, setToolsLoading] = useState(false);
  const [resultKey, setResultKey] = useState(0);
  const envKeys = Object.keys(envValues);
  const isRemote = transport === "http" || transport === "sse";
  // 测试连接只认已保存的 row.id：表单有未保存改动时不能把旧结果当成新配置的结果。
  const signature = JSON.stringify([
    name,
    transport,
    command,
    args,
    url,
    auth,
    oauthClientId,
    oauthScopes,
    oauthSecret,
    envFile,
    envValues,
  ]);
  const [baseline] = useState(signature);
  const dirty = signature !== baseline;

  useEffect(() => {
    if (!dirty) return;
    setTestError(null);
    setTestCount(null);
    setTools(undefined);
  }, [dirty]);

  async function save() {
    setSaving(true);
    setError(null);
    try {
      const envPayload: [string, string][] | undefined =
        transport === "stdio" && (row?.env?.length || envKeys.length)
          ? envKeys.map((k) => [k, (envValues[k] ?? "").trim()] as [string, string])
          : row
            ? undefined
            : [];
      await mcpServerSave({
        id: row?.id,
        name: name.trim(),
        transport,
        command: transport === "stdio" ? command.trim() : null,
        args:
          transport === "stdio"
            ? args.trim().split(/\s+/).filter(Boolean)
            : [],
        url: isRemote ? url.trim() : null,
        headers:
          isRemote && auth.trim() && !auth.includes("•")
            ? [["Authorization", auth.trim()]]
            : isRemote
              ? undefined
              : [],
        env: envPayload,
        oauthClientId: isRemote ? oauthClientId.trim() || null : null,
        oauthScopes: isRemote ? oauthScopes.trim() || null : null,
        envFile: transport === "stdio" ? envFile.trim() || null : null,
        oauthClientSecret: isRemote ? oauthSecret.trim() || null : null,
      });
      await onSaved();
    } catch (e) {
      setError(humanizeAgentError(e));
    } finally {
      setSaving(false);
    }
  }

  async function runTest() {
    if (!row) return;
    setTesting(true);
    setTestError(null);
    setTestCount(null);
    setTools(undefined);
    try {
      const count = await mcpServerTest(row.id);
      setToolsLoading(true);
      const list = await mcpServerTools(row.id);
      setTools([...list].sort((a, b) => a.name.localeCompare(b.name)));
      setTestCount(count);
      setResultKey((n) => n + 1);
      await onTested?.(row.id);
    } catch (e) {
      setTestError(humanizeAgentError(e));
    } finally {
      setTesting(false);
      setToolsLoading(false);
    }
  }

  return (
    <Dialog
      open
      onClose={onClose}
      title={row ? "编辑 MCP server" : "接入 MCP server"}
      titleId="mcp-form-title"
      boxClassName="flex max-h-[86vh] flex-col"
      actions={
        <>
          <Button variant="ghost" size="sm" onClick={onClose}>
            取消
          </Button>
          {row ? (
            <Button
              variant="secondary"
              size="sm"
              loading={testing}
              disabled={saving || dirty}
              title={
                dirty ? "先保存当前修改，再测试连接" : "测试已保存的配置"
              }
              onClick={() => void runTest()}
            >
              {testing ? "测试中…" : "测试连接"}
            </Button>
          ) : null}
          <Button
            variant="primary"
            size="sm"
            loading={saving}
            disabled={!name.trim() || testing}
            onClick={() => void save()}
          >
            {saving ? "保存中…" : "保存"}
          </Button>
        </>
      }
    >
      <div className="max-h-[min(68vh,560px)] overflow-y-auto">
        <Field label="名称">
          <Input
            size="sm"
            value={name}
            onChange={(e) => setName(e.target.value)}
            placeholder="例：文件检索"
          />
        </Field>

        <Field label="传输" asDiv>
          <div className="flex gap-1.5">
            <Button
              variant={transport === "stdio" ? "secondary" : "ghost"}
              size="xs"
              onClick={() => setTransport("stdio")}
            >
              stdio（本机）
            </Button>
            <Button
              variant={transport === "http" ? "secondary" : "ghost"}
              size="xs"
              onClick={() => setTransport("http")}
            >
              http（远程）
            </Button>
            <Button
              variant={transport === "sse" ? "secondary" : "ghost"}
              size="xs"
              onClick={() => setTransport("sse")}
            >
              sse
            </Button>
          </div>
        </Field>

        {transport === "stdio" ? (
          <>
            <Field label="可执行文件路径">
              <Input
                size="sm"
                value={command}
                onChange={(e) => setCommand(e.target.value)}
                placeholder="例：/usr/local/bin/mcp-server-fs"
              />
            </Field>
            <Field label="启动参数（空格分隔）">
              <Input
                size="sm"
                value={args}
                onChange={(e) => setArgs(e.target.value)}
                placeholder="--root ~/docs 或 ${userHome}/docs"
              />
            </Field>
            <Field label="envFile（可选）">
              <Input
                size="sm"
                value={envFile}
                onChange={(e) => setEnvFile(e.target.value)}
                placeholder="~/.config/mcp.env"
              />
            </Field>
            {envKeys.map((key) => (
              <Field key={key} label={`环境变量 ${key}`}>
                <Input
                  size="sm"
                  type="password"
                  autoComplete="off"
                  value={envValues[key] ?? ""}
                  onChange={(e) =>
                    setEnvValues((prev) => ({ ...prev, [key]: e.target.value }))
                  }
                  placeholder={
                    row?.env.find(([k]) => k === key)?.[1]?.includes("•")
                      ? "已保存，留空不改"
                      : "必填后再启用"
                  }
                />
              </Field>
            ))}
          </>
        ) : (
          <>
            <Field label="端点 URL">
              <Input
                size="sm"
                value={url}
                onChange={(e) => setUrl(e.target.value)}
                placeholder="https://mcp.example.com/v1"
              />
            </Field>
            <Field label="Authorization（可留空；OAuth 优先）">
              <Input
                size="sm"
                value={auth}
                onChange={(e) => setAuth(e.target.value)}
                placeholder="Bearer sk-…（已保存则留空）"
              />
            </Field>
            <Field label="OAuth CLIENT_ID">
              <Input
                size="sm"
                value={oauthClientId}
                onChange={(e) => setOauthClientId(e.target.value)}
                placeholder="静态 client id"
              />
            </Field>
            <Field label="OAuth scopes（空格分隔）">
              <Input
                size="sm"
                value={oauthScopes}
                onChange={(e) => setOauthScopes(e.target.value)}
                placeholder="例：mcp read"
              />
            </Field>
            <Field label="OAuth CLIENT_SECRET（只写不读）">
              <Input
                size="sm"
                type="password"
                autoComplete="off"
                value={oauthSecret}
                onChange={(e) => setOauthSecret(e.target.value)}
                placeholder="留空不改"
              />
            </Field>
          </>
        )}

        {isRemote ? (
          <p
            className="my-2 rounded-sm bg-[color-mix(in_srgb,var(--warn)_12%,transparent)] px-2.5 py-2 text-sm text-warn"
            data-testid="privacy-hint"
          >
            ⚠ 远程工具由外部服务处理：对话参数会发往 {url || "该地址"}。OAuth
            token 仅存本机，不会进前端。记忆与人格上下文不会出设备。
          </p>
        ) : null}

        <InlineAlert>{error}</InlineAlert>
        <InlineAlert>{dirty ? null : testError}</InlineAlert>
        {row && dirty ? (
          <p className={`${hintLine} mt-2`} data-testid="mcp-form-dirty-hint">
            已修改字段：保存后才能测试连接。
          </p>
        ) : null}
        {testing ? (
          <p className={`${hintLine} mt-2`} role="status">
            正在连接并拉取工具清单…
          </p>
        ) : null}
        {testCount != null && row && !dirty ? (
          <div className="mt-2 flex flex-col gap-1.5" data-testid="mcp-form-test-result">
            <p className="m-0 text-[12px] leading-[1.45] text-muted" role="status">
              测试通过 · {testCount} 工具
            </p>
            <McpToolCachePanel
              key={resultKey}
              serverId={row.id}
              tools={tools}
              toolsLoading={toolsLoading}
              resultTestId="mcp-form-result"
              toolsTestId="mcp-form-tools"
              containedScroll={false}
            />
          </div>
        ) : null}
      </div>
    </Dialog>
  );
}
