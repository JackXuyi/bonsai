"use client";

import { useState } from "react";
import { Button } from "@/components/ui/Button";
import { Dialog } from "@/components/ui/Dialog";
import { Field } from "@/components/ui/Field";
import { InlineAlert } from "@/components/ui/InlineAlert";
import { Input } from "@/components/ui/Input";
import { humanizeAgentError, mcpServerSave } from "@/lib/commands";
import type { McpServerRow } from "@/lib/types";

export function McpFormModal({
  row,
  onClose,
  onSaved,
}: {
  row: McpServerRow | null;
  onClose: () => void;
  onSaved: () => Promise<void>;
}) {
  const [name, setName] = useState(row?.name ?? "");
  const [transport, setTransport] = useState<"stdio" | "http">(
    row?.transport ?? "stdio"
  );
  const [command, setCommand] = useState(row?.command ?? "");
  const [args, setArgs] = useState(row?.args.join(" ") ?? "");
  const [url, setUrl] = useState(row?.url ?? "");
  const [auth, setAuth] = useState(
    row?.headers.find(([k]) => k.toLowerCase() === "authorization")?.[1] ?? ""
  );
  const [envValues, setEnvValues] = useState<Record<string, string>>(() =>
    Object.fromEntries((row?.env ?? []).map(([k, v]) => [k, v.includes("•") ? "" : v])),
  );
  const [error, setError] = useState<string | null>(null);
  const [saving, setSaving] = useState(false);
  const envKeys = Object.keys(envValues);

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
        url: transport === "http" ? url.trim() : null,
        headers:
          transport === "http" && auth.trim()
            ? [["Authorization", auth.trim()]]
            : [],
        env: envPayload,
      });
      await onSaved();
    } catch (e) {
      setError(humanizeAgentError(e));
    } finally {
      setSaving(false);
    }
  }

  return (
    <Dialog
      open
      onClose={onClose}
      title={row ? "编辑 MCP server" : "接入 MCP server"}
      titleId="mcp-form-title"
      boxClassName="flex flex-col"
      actions={
        <>
          <Button variant="ghost" size="sm" onClick={onClose}>
            取消
          </Button>
          <Button
            variant="primary"
            size="sm"
            loading={saving}
            disabled={!name.trim()}
            onClick={() => void save()}
          >
            {saving ? "保存中…" : "保存"}
          </Button>
        </>
      }
    >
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
              placeholder="--root ~/docs"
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
          <Field label="Authorization（可留空）">
            <Input
              size="sm"
              value={auth}
              onChange={(e) => setAuth(e.target.value)}
              placeholder="Bearer sk-…"
            />
          </Field>
        </>
      )}

      {transport === "http" ? (
        <p
          className="my-2 rounded-sm bg-[color-mix(in_srgb,var(--warn)_12%,transparent)] px-2.5 py-2 text-sm text-warn"
          data-testid="privacy-hint"
        >
          ⚠ 远程工具由外部服务处理：对话参数会发往 {url || "该地址"}。记忆与人格上下文不会出设备。
        </p>
      ) : null}

      <InlineAlert>{error}</InlineAlert>
    </Dialog>
  );
}
