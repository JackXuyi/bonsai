"use client";

// 远端加载表单：GitHub 仓库/目录/raw、GitLab blob、任意 https SKILL.md。
// 联网只在点「加载」时发生，没有后台轮询。
import { useState } from "react";
import { Button } from "@/components/ui/Button";
import { Field } from "@/components/ui/Field";
import { InlineAlert } from "@/components/ui/InlineAlert";
import { Input } from "@/components/ui/Input";
import { humanizeAgentError, skillLoadRemote } from "@/lib/commands";
import { skillDialogFoot, skillNote } from "./skillClasses";

export function SkillRemoteForm({ onDone }: { onDone: () => void }) {
  const [url, setUrl] = useState("");
  const [id, setId] = useState("");
  const [error, setError] = useState<string | null>(null);
  const [busy, setBusy] = useState(false);

  async function submit() {
    if (!url.trim()) {
      setError("先贴一个链接");
      return;
    }
    setBusy(true);
    setError(null);
    try {
      await skillLoadRemote(url.trim(), id.trim() || undefined);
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
        支持 GitHub 仓库（<code>github.com/owner/repo</code>）、子目录
        （<code>…/tree/main/skills/gmp</code>）、浏览器里的
        <code>…/blob/main/…/SKILL.md</code>、<code>raw.githubusercontent.com</code> 链接，
        以及任意以 <code>.md</code> 结尾的 https 链接（单文件，不带引用）。
        仓库根若有多个技能包，会列出 id，请改贴其中一个子目录。
        <br />
        只在你点「加载」时联网；内容按外部来源处理（注入黑名单 + untrusted 标注 + 大小上限：
        SKILL.md ≤64KB、点名引用 ≤24KB×8）。脚本不会下载或执行。
      </p>
      <InlineAlert>{error}</InlineAlert>
      <Field label="链接">
        <Input
          size="sm"
          data-testid="skill-remote-url"
          value={url}
          onChange={(e) => setUrl(e.target.value)}
          placeholder="https://github.com/owner/repo/tree/main/skills/gmp"
        />
      </Field>
      <Field label="id（可选，留空从链接推导）">
        <Input
          size="sm"
          data-testid="skill-remote-id"
          value={id}
          onChange={(e) => setId(e.target.value)}
          placeholder="gmp-assistant"
        />
      </Field>
      <div className={skillDialogFoot}>
        <Button
          variant="primary"
          size="sm"
          data-testid="skill-remote-submit"
          loading={busy}
          onClick={() => void submit()}
        >
          {busy ? "加载中…" : "加载"}
        </Button>
      </div>
    </>
  );
}
