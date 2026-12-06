"use client";

// 技能预览页（skill_read）：通用文档布局——名称 / 版本 / 描述等元信息 +
// markdown 正文与引用。自动草稿：先看流程，再在页脚决定启用。
import { useEffect, useRef, useState } from "react";
import { MarkdownText } from "@/components/chat/MarkdownText";
import { Button } from "@/components/ui/Button";
import { InlineAlert } from "@/components/ui/InlineAlert";
import { humanizeAgentError, skillRead } from "@/lib/commands";
import type { SkillDetail } from "@/lib/types";
import { cn } from "@/lib/cn";
import { hintLine } from "@/lib/uiText";

function formatBytes(n: number): string {
  if (n < 1024) return `${n} B`;
  if (n < 1024 * 1024) return `${(n / 1024).toFixed(1)} KB`;
  return `${(n / (1024 * 1024)).toFixed(1)} MB`;
}

export function SkillPreviewDialog({
  open,
  id,
  onClose,
  onEnable,
  enabling = false,
}: {
  open: boolean;
  id: string | null;
  onClose: () => void;
  /** 未启用包：页脚「启用」；启用后由父级关窗并刷新。 */
  onEnable?: (id: string) => void | Promise<void>;
  enabling?: boolean;
}) {
  const ref = useRef<HTMLDialogElement>(null);
  const [detail, setDetail] = useState<SkillDetail | null>(null);
  const [error, setError] = useState<string | null>(null);
  const [loading, setLoading] = useState(false);

  useEffect(() => {
    const el = ref.current;
    if (!el) return;
    if (open && !el.open) el.showModal();
    if (!open && el.open) el.close();
  }, [open]);

  useEffect(() => {
    if (!open || !id) return;
    setDetail(null);
    setError(null);
    setLoading(true);
    skillRead(id)
      .then(setDetail)
      .catch((e) => setError(humanizeAgentError(e)))
      .finally(() => setLoading(false));
  }, [open, id]);

  const canEnable = Boolean(detail && !detail.enabled && onEnable && id);

  return (
    <dialog
      ref={ref}
      className="skill-dialog skill-preview-dialog"
      data-testid="skill-preview-dialog"
      onClick={(e) => {
        if (e.target === ref.current) onClose();
      }}
      onClose={onClose}
    >
      <div className="dialog-head">
        <span>{canEnable ? "检查流程后再启用" : "技能详情"}</span>
        <button type="button" aria-label="关闭" onClick={onClose}>
          <svg viewBox="0 0 24 24" aria-hidden="true">
            <line x1="18" y1="6" x2="6" y2="18" />
            <line x1="6" y1="6" x2="18" y2="18" />
          </svg>
        </button>
      </div>
      <InlineAlert>{error}</InlineAlert>
      {loading && !detail && !error && (
        <p className={cn(hintLine, "skill-preview-loading")}>读取中…</p>
      )}
      {detail && (
        <div className="dialog-body skill-preview" data-testid="skill-preview-body">
          <header className="skill-preview-hero">
            <h1 className="skill-preview-title">{detail.name}</h1>
            <p className="skill-preview-id">
              <code>{detail.id}</code>
            </p>
          </header>

          <dl className="skill-preview-meta" data-testid="skill-preview-meta">
            <div className="skill-preview-meta-row">
              <dt>名称</dt>
              <dd>{detail.name}</dd>
            </div>
            <div className="skill-preview-meta-row">
              <dt>版本</dt>
              <dd data-testid="skill-preview-version">
                {detail.version?.trim() ? detail.version : "—"}
              </dd>
            </div>
            <div className="skill-preview-meta-row">
              <dt>状态</dt>
              <dd>{detail.enabled ? "已启用" : "未启用草稿"}</dd>
            </div>
            <div className="skill-preview-meta-row">
              <dt>体积</dt>
              <dd>{formatBytes(detail.sizeBytes)}</dd>
            </div>
            <div className="skill-preview-meta-row skill-preview-meta-desc">
              <dt>描述</dt>
              <dd>{detail.description}</dd>
            </div>
          </dl>

          <section className="skill-preview-section" aria-label="正文">
            <h2 className="skill-preview-section-title">正文</h2>
            <div className="skill-preview-doc" data-testid="skill-preview-markdown">
              <MarkdownText text={detail.body} />
            </div>
          </section>

          {detail.refs.map((r) => (
            <section
              key={r.name}
              className="skill-preview-section"
              aria-label={`引用 ${r.name}`}
            >
              <h2 className="skill-preview-section-title">引用 · {r.name}</h2>
              <div className="skill-preview-doc">
                <MarkdownText text={r.content} />
              </div>
            </section>
          ))}

          {canEnable ? (
            <div className="skill-dialog-foot" data-testid="skill-preview-enable-foot">
              <p className={cn(hintLine, "mr-auto")}>确认流程可复用后再启用</p>
              <Button variant="ghost" size="sm" onClick={onClose}>
                稍后再说
              </Button>
              <Button
                variant="primary"
                size="sm"
                loading={enabling}
                data-testid="skill-preview-enable"
                onClick={() => void onEnable?.(detail.id)}
              >
                {enabling ? "启用中…" : "启用此技能"}
              </Button>
            </div>
          ) : null}
        </div>
      )}
    </dialog>
  );
}
