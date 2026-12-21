"use client";

// 目录 / zip 导入：系统选择器。目录名或 zip 内文件夹名推导 id。
import { useState } from "react";
import { Button } from "@/components/ui/Button";
import { Field } from "@/components/ui/Field";
import { InlineAlert } from "@/components/ui/InlineAlert";
import { Input } from "@/components/ui/Input";
import {
  fsPickDirectory,
  humanizeAgentError,
  skillImport,
  skillPickZip,
} from "@/lib/commands";
import { skillDialogFoot, skillInputRow, skillNote } from "./skillClasses";

export function SkillImportForm({ onDone }: { onDone: () => void }) {
  const [source, setSource] = useState("");
  const [error, setError] = useState<string | null>(null);
  const [busy, setBusy] = useState(false);

  async function pickDir() {
    const picked = await fsPickDirectory();
    if (picked) {
      setSource(picked);
      setError(null);
    }
  }

  async function pickZip() {
    const picked = await skillPickZip();
    if (picked) {
      setSource(picked);
      setError(null);
    }
  }

  async function submit() {
    if (!source.trim()) {
      setError("先选一个含 SKILL.md 的技能包文件夹，或一个 .zip");
      return;
    }
    setBusy(true);
    setError(null);
    try {
      await skillImport(source.trim());
      onDone();
    } catch (e) {
      setError(humanizeAgentError(e));
    } finally {
      setBusy(false);
    }
  }

  return (
    <>
      <p className={skillNote}>
        支持通用 Agent Skills 包：文件夹或 zip，内含 <code>SKILL.md</code>
        （≤64KB）。正文里的相对路径 <code>.md</code> 会一并载入；
        <code>scripts/</code> 不拷贝、不执行。目录名会收成合法 id。
        若选中的是装着多个技能的父目录，会列出 id 让你改选其中一个。
      </p>
      <InlineAlert>{error}</InlineAlert>
      <Field label="技能包目录或 zip">
        <div className={skillInputRow}>
          <Input
            size="sm"
            data-testid="skill-import-source"
            value={source}
            onChange={(e) => setSource(e.target.value)}
            placeholder="/path/to/my-skill"
          />
          <Button variant="ghost" size="sm" disabled={busy} onClick={() => void pickDir()}>
            选择目录
          </Button>
          <Button
            variant="ghost"
            size="sm"
            disabled={busy}
            data-testid="skill-import-zip"
            onClick={() => void pickZip()}
          >
            选择 zip
          </Button>
        </div>
      </Field>
      <div className={skillDialogFoot}>
        <Button variant="primary" size="sm" loading={busy} onClick={() => void submit()}>
          {busy ? "导入中…" : "导入"}
        </Button>
      </div>
    </>
  );
}
