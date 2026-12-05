"use client";

// plan-mcp-parity v2 M1：MCP form elicitation 独立对话框（与 Ask 审批分离）。
import { useEffect, useMemo, useRef, useState } from "react";
import { mcpElicitationReply, mcpOpenExternalUrl } from "@/lib/commands";
import type {
  McpElicitationEvent,
  McpElicitProp,
} from "@/lib/types/agent";
import { useTauriEvent } from "@/lib/tauriListen";
import { Button } from "@/components/ui/Button";
import { Dialog } from "@/components/ui/Dialog";
import { Field } from "@/components/ui/Field";
import { Input } from "@/components/ui/Input";
import { Segmented } from "@/components/ui/Segmented";
import { Toggle } from "@/components/ui/Toggle";
import { toast } from "@/lib/stores/uiStore";

export const ELICIT_WAIT_SECS = 120;

export interface McpElicitationDialogProps {
  /** 测试注入；生产由事件驱动 */
  initial?: McpElicitationEvent | null;
}

type Values = Record<string, string | number | boolean>;

function propEntries(schema: McpElicitationEvent["schema"]): [string, McpElicitProp][] {
  const props = schema?.properties ?? {};
  const required = new Set(schema?.required ?? []);
  const keys = Object.keys(props);
  keys.sort((a, b) => {
    const ar = required.has(a) ? 0 : 1;
    const br = required.has(b) ? 0 : 1;
    if (ar !== br) return ar - br;
    return a.localeCompare(b);
  });
  return keys.map((k) => [k, props[k] ?? {}]);
}

function defaultValues(schema: McpElicitationEvent["schema"]): Values {
  const out: Values = {};
  for (const [key, prop] of propEntries(schema)) {
    if (prop.sensitive) continue;
    if (prop.default !== undefined) {
      const d = prop.default;
      if (typeof d === "string" || typeof d === "number" || typeof d === "boolean") {
        out[key] = d;
      }
      continue;
    }
    if (prop.type === "boolean") out[key] = false;
  }
  return out;
}

export function McpElicitationDialog({ initial = null }: McpElicitationDialogProps) {
  const [req, setReq] = useState<McpElicitationEvent | null>(initial);
  const [values, setValues] = useState<Values>({});
  const [busy, setBusy] = useState(false);
  const [error, setError] = useState<string | null>(null);
  const [leftSecs, setLeftSecs] = useState(ELICIT_WAIT_SECS);
  const startedAt = useRef(0);

  useTauriEvent<McpElicitationEvent>("mcp:elicitation", (payload) => {
    if (payload.mode !== "form" && payload.mode !== "url") return;
    setReq(payload);
    setValues(payload.mode === "form" ? defaultValues(payload.schema) : {});
    setBusy(false);
    setError(null);
    startedAt.current = Date.now();
    setLeftSecs(payload.waitSecs || ELICIT_WAIT_SECS);
  });

  useEffect(() => {
    if (initial) {
      setReq(initial);
      setValues(defaultValues(initial.schema));
      startedAt.current = Date.now();
      setLeftSecs(initial.waitSecs || ELICIT_WAIT_SECS);
    }
  }, [initial]);

  const waitSecs = req?.waitSecs || ELICIT_WAIT_SECS;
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
    void reply("cancel");
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, [stale]);

  const fields = useMemo(() => (req ? propEntries(req.schema) : []), [req]);
  const required = useMemo(
    () => new Set(req?.schema?.required ?? []),
    [req],
  );

  async function reply(action: "accept" | "decline" | "cancel") {
    if (!req || busy) return;
    setBusy(true);
    setError(null);
    try {
      let content: Record<string, unknown> | undefined;
      if (action === "accept" && req.mode === "form") {
        for (const [key, prop] of fields) {
          if (prop.sensitive && required.has(key)) {
            setError("含敏感字段，请拒绝并改用安全登录方式");
            setBusy(false);
            return;
          }
          if (required.has(key) && !prop.sensitive) {
            const v = values[key];
            if (v === undefined || v === "") {
              setError(`请填写「${prop.title || key}」`);
              setBusy(false);
              return;
            }
          }
        }
        content = {};
        for (const [key, prop] of fields) {
          if (prop.sensitive) continue;
          if (values[key] !== undefined) content[key] = values[key];
        }
      }
      if (action === "accept" && req.mode === "url" && req.url) {
        await mcpOpenExternalUrl(req.url);
      }
      const ok = await mcpElicitationReply(req.id, action, content);
      if (!ok && action !== "cancel") {
        toast("该请求已过期");
      }
      setReq(null);
    } catch (e) {
      const msg = e instanceof Error ? e.message : String(e);
      if (msg.includes("sensitive")) {
        setError("请勿在此填写密码或令牌");
      } else if (msg.includes("missing_required")) {
        setError("还有必填项未填");
      } else {
        setError(msg || "提交失败");
      }
      setBusy(false);
      return;
    }
    setBusy(false);
  }

  if (!req) return null;

  const who = req.serverName ? `「${req.serverName}」` : "MCP";
  const isUrl = req.mode === "url";

  return (
    <Dialog
      open
      onClose={() => void reply("cancel")}
      title={isUrl ? `来自 MCP · ${who}（外部登录）` : `来自 MCP · ${who}`}
      titleId="mcp-elicit-title"
      description={req.message}
      data-testid="mcp-elicit-dialog"
      actions={
        <>
          <Button
            type="button"
            variant="ghost"
            disabled={busy || stale}
            onClick={() => void reply("cancel")}
          >
            取消
          </Button>
          <Button
            type="button"
            variant="ghost"
            disabled={busy || stale}
            onClick={() => void reply("decline")}
            data-testid="mcp-elicit-decline"
          >
            {isUrl ? "拒绝" : "拒绝提供"}
          </Button>
          <Button
            type="button"
            variant="primary"
            disabled={busy || stale}
            onClick={() => void reply("accept")}
            data-testid="mcp-elicit-accept"
          >
            {isUrl ? "在浏览器打开" : "提交"}
          </Button>
        </>
      }
    >
      <p className="m-0 mb-2 text-xs text-muted" data-testid="mcp-elicit-timer">
        {stale ? "已超时" : `${leftSecs}s 内回答`}
        {isUrl
          ? ` · 将打开 ${req.host || "未知主机"}`
          : " · 勿在此填写密码 / API 令牌"}
      </p>
      {error ? (
        <p className="m-0 mb-2 text-xs text-danger" data-testid="mcp-elicit-error">
          {error}
        </p>
      ) : null}
      {isUrl ? (
        <p className="m-0 break-all rounded-[6px] border border-solid border-line-soft bg-bg-sunk px-2.5 py-2 text-xs text-ink">
          {req.url}
        </p>
      ) : (
        <div className="flex max-h-[50vh] flex-col gap-1 overflow-y-auto">
          {fields.map(([key, prop]) => (
            <ElicitField
              key={key}
              name={key}
              prop={prop}
              required={required.has(key)}
              value={values[key]}
              disabled={busy || stale || Boolean(prop.sensitive)}
              onChange={(v) => setValues((prev) => ({ ...prev, [key]: v }))}
            />
          ))}
        </div>
      )}
    </Dialog>
  );
}

function ElicitField({
  name,
  prop,
  required,
  value,
  disabled,
  onChange,
}: {
  name: string;
  prop: McpElicitProp;
  required: boolean;
  value: string | number | boolean | undefined;
  disabled: boolean;
  onChange: (v: string | number | boolean) => void;
}) {
  const label = `${prop.title || name}${required ? " *" : ""}`;
  if (prop.sensitive) {
    return (
      <Field label={label}>
        <p className="m-0 text-xs text-muted">敏感字段已禁用（请改用安全登录）</p>
      </Field>
    );
  }
  const opts = [
    ...(prop.enum ?? []),
    ...(prop.oneOf ?? []).map((o) => o.const).filter((x): x is string => Boolean(x)),
  ];
  if (opts.length > 0) {
    const current = String(value ?? opts[0] ?? "");
    return (
      <Field label={label}>
        <Segmented
          value={current}
          onChange={(v) => onChange(v)}
          options={opts.map((o) => ({ value: o, label: o }))}
          disabled={disabled}
        />
      </Field>
    );
  }
  if (prop.type === "boolean") {
    return (
      <Field label={label} asDiv>
        <Toggle
          checked={Boolean(value)}
          onCheckedChange={(c) => onChange(c)}
          disabled={disabled}
          srLabel={label}
        />
      </Field>
    );
  }
  const inputType =
    prop.type === "number" || prop.type === "integer"
      ? "number"
      : prop.format === "email"
        ? "email"
        : "text";
  return (
    <Field label={label}>
      <Input
        type={inputType}
        value={value === undefined || typeof value === "boolean" ? "" : String(value)}
        disabled={disabled}
        onChange={(e) => {
          const raw = e.target.value;
          if (inputType === "number") {
            const n = Number(raw);
            onChange(Number.isFinite(n) ? n : raw);
          } else {
            onChange(raw);
          }
        }}
        data-testid={`mcp-elicit-field-${name}`}
      />
    </Field>
  );
}
