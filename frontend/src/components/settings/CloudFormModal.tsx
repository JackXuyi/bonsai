"use client";

// 添加 / 编辑云端模型（spec-m2 §3）：名称 / 类型 / 接口地址 / API Key / 模型名
// + 内联「测试连接」。官方 OpenAI 与 Claude 锁定端点（spec-m2.1 §1）；
// 编辑态 key 留空 = 保持原 key。
import { useState } from "react";
import { Button } from "@/components/ui/Button";
import { Dialog } from "@/components/ui/Dialog";
import { Field } from "@/components/ui/Field";
import { Input } from "@/components/ui/Input";
import { Select } from "@/components/ui/Select";
import type {
  CloudEntryInput,
  CloudEntryKind,
  CloudEntryView,
  CloudTestReport,
} from "@/lib/types";
import { hintLine } from "@/lib/uiText";
import { settingsField, testError, testLine } from "./settingsClasses";

const OPENAI_BASE = "https://api.openai.com/v1";
// 与 Rust 侧 ANTHROPIC_BASE_URL 一致：不带 /v1，客户端自己拼 /v1/messages。
const ANTHROPIC_BASE = "https://api.anthropic.com";

const KIND_OPTIONS: { value: CloudEntryKind; label: string }[] = [
  { value: "custom", label: "自定义 OpenAI 兼容" },
  { value: "openai", label: "OpenAI 官方" },
  { value: "claude", label: "Claude 官方" },
];

/** 官方类型的固定端点；`custom` 返回 null（用户自己填）。 */
function officialBase(kind: CloudEntryKind): string | null {
  if (kind === "openai") return OPENAI_BASE;
  if (kind === "claude") return ANTHROPIC_BASE;
  return null;
}

/** 模型名的示例值跟着类型走，省一次查文档。 */
const MODEL_PLACEHOLDER: Record<CloudEntryKind, string> = {
  custom: "deepseek-chat",
  openai: "gpt-4o-mini",
  claude: "claude-3-5-sonnet-latest",
};

interface CloudFormModalProps {
  /** 编辑态：预填脱敏信息（key 不回填明文，留空即保持） */
  entry?: CloudEntryView;
  onClose: () => void;
  onSave: (input: CloudEntryInput) => Promise<boolean>;
  onTest: (input: CloudEntryInput) => Promise<CloudTestReport | null>;
}

type TestState =
  | { kind: "idle" }
  | { kind: "testing" }
  | { kind: "ok"; latencyMs: number }
  | { kind: "fail" };

export function CloudFormModal({ entry, onClose, onSave, onTest }: CloudFormModalProps) {
  const [name, setName] = useState(entry?.name ?? "");
  const [kind, setKind] = useState<CloudEntryKind>(entry?.kind ?? "custom");
  const [baseUrl, setBaseUrl] = useState(entry?.baseUrl ?? "");
  const [model, setModel] = useState(entry?.model ?? "");
  const [key, setKey] = useState("");
  const [test, setTest] = useState<TestState>({ kind: "idle" });
  const [error, setError] = useState<string | null>(null);
  const [saving, setSaving] = useState(false);

  const official = officialBase(kind);

  function build(): CloudEntryInput | null {
    const trimmedName = name.trim();
    const trimmedModel = model.trim();
    if (!trimmedName) {
      setError("名字不能空");
      return null;
    }
    if (!trimmedModel) {
      setError("模型名不能空");
      return null;
    }
    if (!official && !/^https?:\/\/[^\s/]+/i.test(baseUrl.trim())) {
      setError("接口地址要是 http(s) 开头的完整地址");
      return null;
    }
    // 编辑态留空 = 保持原 key（后端同样按此处理）
    if (!entry && !key.trim()) {
      setError("API Key 不能空");
      return null;
    }
    return {
      id: entry?.id,
      name: trimmedName,
      kind,
      baseUrl: official ?? baseUrl.trim(),
      model: trimmedModel,
      key: key.trim(),
    };
  }

  async function runTest() {
    const input = build();
    if (!input) return;
    setError(null);
    setTest({ kind: "testing" });
    const report = await onTest(input);
    setTest(report ? { kind: "ok", latencyMs: report.latencyMs } : { kind: "fail" });
  }

  async function save() {
    const input = build();
    if (!input || saving) return;
    setSaving(true);
    setError(null);
    const ok = await onSave(input);
    setSaving(false);
    if (ok) onClose();
  }

  return (
    <Dialog
      open
      onClose={onClose}
      title={entry ? "编辑云端模型" : "添加云端模型"}
      titleId="cloud-form-title"
      boxClassName="w-[560px] max-w-[92vw] flex flex-col gap-1.5"
      actions={
        <>
          <Button variant="ghost" size="sm" onClick={onClose}>
            取消
          </Button>
          <Button
            variant="secondary"
            size="sm"
            loading={test.kind === "testing"}
            onClick={() => void runTest()}
          >
            测试连接
          </Button>
          <Button
            variant="primary"
            size="sm"
            loading={saving}
            onClick={() => void save()}
          >
            {saving ? "保存中…" : "保存"}
          </Button>
        </>
      }
    >
      <Field label="名称" className={settingsField}>
        <Input
          size="sm"
          value={name}
          onChange={(e) => setName(e.target.value)}
          placeholder="例：阿盆的 DeepSeek"
          autoFocus
        />
      </Field>

      <Field label="类型" className={settingsField}>
        <Select
          size="sm"
          value={kind}
          onChange={(e) => setKind(e.target.value as CloudEntryKind)}
          options={KIND_OPTIONS}
          aria-label="类型"
        />
      </Field>

      {official ? (
        <p className={hintLine}>官方端点固定为 {official}</p>
      ) : (
        <Field label="接口地址（/v1）" className={settingsField}>
          <Input
            size="sm"
            value={baseUrl}
            onChange={(e) => setBaseUrl(e.target.value)}
            placeholder="https://api.deepseek.com/v1"
          />
        </Field>
      )}

      <Field label="API Key" className={settingsField}>
        <Input
          size="sm"
          type="password"
          value={key}
          onChange={(e) => setKey(e.target.value)}
          placeholder={entry ? "留空保持原 key" : "sk-…"}
        />
      </Field>

      <Field label="模型名" className={settingsField}>
        <Input
          size="sm"
          value={model}
          onChange={(e) => setModel(e.target.value)}
          placeholder={MODEL_PLACEHOLDER[kind]}
        />
      </Field>

      <div className={testLine(test.kind)} role="status">
        {test.kind === "testing" && "测试中…"}
        {test.kind === "ok" && `✓ 测试通过 · 1 token · ${(test.latencyMs / 1000).toFixed(1)}s`}
        {test.kind === "fail" && "✕ 没通过：检查地址 / Key / 模型名"}
        {error && <span className={testError}>{error}</span>}
      </div>
    </Dialog>
  );
}
