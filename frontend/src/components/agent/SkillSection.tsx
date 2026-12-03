"use client";

// Skill 管理卡（spec-s6 §2）+ 自动提取草稿（plan-skill-auto-extract M2）。
import { useCallback, useEffect, useState } from "react";
import { Button } from "@/components/ui/Button";
import {
  humanizeAgentError,
  skillAutoCandidates,
  skillAutoDismiss,
  skillAutoGetEnabled,
  skillAutoPruneDrafts,
  skillAutoSetEnabled,
  skillExtractNow,
  skillList,
  skillRemove,
  skillToggle,
} from "@/lib/commands";
import type { SkillAutoCandidate, SkillView } from "@/lib/types";
import { SkillAddDialog } from "./SkillAddDialog";
import { SkillPreviewDialog } from "./SkillPreviewDialog";

export function SkillSection({
  highlightId = null,
  embedded = false,
}: {
  highlightId?: string | null;
  embedded?: boolean;
}) {
  const [rows, setRows] = useState<SkillView[]>([]);
  const [cands, setCands] = useState<SkillAutoCandidate[]>([]);
  const [autoOn, setAutoOn] = useState(false);
  const [error, setError] = useState<string | null>(null);
  const [busyId, setBusyId] = useState<string | null>(null);
  const [extracting, setExtracting] = useState<string | null>(null);
  const [pruning, setPruning] = useState(false);
  const [previewId, setPreviewId] = useState<string | null>(null);
  const [addOpen, setAddOpen] = useState(false);

  const refresh = useCallback(async () => {
    try {
      const [list, enabled, pending] = await Promise.all([
        skillList(),
        skillAutoGetEnabled(),
        skillAutoCandidates(),
      ]);
      setRows(list);
      setAutoOn(enabled);
      setCands(pending);
      setError(null);
    } catch (e) {
      setError(humanizeAgentError(e));
    }
  }, []);

  useEffect(() => {
    void refresh();
  }, [refresh]);

  async function toggle(id: string, enable: boolean) {
    setBusyId(id);
    try {
      await skillToggle(id, enable);
      setError(null);
      await refresh();
    } catch (e) {
      setError(humanizeAgentError(e));
    } finally {
      setBusyId(null);
    }
  }

  async function setAuto(next: boolean) {
    try {
      await skillAutoSetEnabled(next);
      setAutoOn(next);
      setError(null);
    } catch (e) {
      setError(humanizeAgentError(e));
    }
  }

  async function extract(taskId: string) {
    setExtracting(taskId);
    try {
      await skillExtractNow(taskId);
      setError(null);
      await refresh();
    } catch (e) {
      setError(humanizeAgentError(e));
    } finally {
      setExtracting(null);
    }
  }

  async function pruneDrafts() {
    setPruning(true);
    try {
      await skillAutoPruneDrafts();
      setError(null);
      await refresh();
    } catch (e) {
      setError(humanizeAgentError(e));
    } finally {
      setPruning(false);
    }
  }

  const enabledCount = rows.filter((r) => r.enabled).length;
  const staleDrafts = rows.filter((r) => r.autoExtracted && !r.enabled).length;

  return (
    <div className="card agent-card" data-testid="skill-section">
      <div className="agent-section-head">
        {embedded ? null : <p className="card-title">Skill</p>}
        <div className="agent-section-actions">
          <Button
            variant="primary"
            size="sm"
            data-testid="skill-add-open"
            onClick={() => setAddOpen(true)}
          >
            ＋ 添加技能
          </Button>
        </div>
      </div>

      {error ? <p className="model-error" role="alert">{error}</p> : null}

      <div className="agent-row" data-testid="skill-auto-toggle">
        <div className="agent-row-main">
          <span className="agent-name">自动提取</span>
          <span className="hint-line">
            夜间从成功任务生成草稿（默认关）；启用后需云端对话才会注入
          </span>
        </div>
        <div className="agent-row-actions">
          {staleDrafts > 0 ? (
            <Button
              variant="ghost"
              size="xs"
              data-testid="skill-auto-prune"
              loading={pruning}
              title="删除超过 14 天仍未启用的自动草稿"
              onClick={() => void pruneDrafts()}
            >
              {pruning ? "清理中…" : `清理过期草稿 (${staleDrafts})`}
            </Button>
          ) : null}
          <Button
            variant={autoOn ? "danger" : "secondary"}
            size="xs"
            data-testid="skill-auto-enabled"
            onClick={() => void setAuto(!autoOn)}
          >
            {autoOn ? "关闭自动" : "开启自动"}
          </Button>
        </div>
      </div>

      {cands.length > 0 ? (
        <div className="agent-list" data-testid="skill-auto-candidates">
          <p className="hint-line">待提取候选</p>
          {cands.map((c) => (
            <div key={c.taskId} className="agent-row">
              <div className="agent-row-main">
                <span className="agent-name">{c.goal || c.taskId}</span>
                <span className="hint-line">
                  {c.explicit ? "显式固化 · " : ""}
                  {c.okTools} 次工具 · {c.chainKey || "—"}
                </span>
              </div>
              <div className="agent-row-actions">
                <Button
                  variant="secondary"
                  size="xs"
                  loading={extracting === c.taskId}
                  data-testid={`skill-extract-${c.taskId}`}
                  onClick={() => void extract(c.taskId)}
                >
                  {extracting === c.taskId ? "生成中…" : "立即提取"}
                </Button>
                <Button
                  variant="ghost"
                  size="xs"
                  onClick={async () => {
                    try {
                      await skillAutoDismiss(c.taskId);
                      await refresh();
                    } catch (e) {
                      setError(humanizeAgentError(e));
                    }
                  }}
                >
                  丢弃
                </Button>
              </div>
            </div>
          ))}
        </div>
      ) : null}

      {rows.length === 0 ? (
        <p className="hint-line">
          点「添加技能」目录导入 / 手写创建 / 从远端加载，或把包放进应用数据
          skills/&lt;id&gt;/。列表实时扫描，无需手动刷新。
        </p>
      ) : (
        <div className="agent-list">
          {rows.map((s) => (
            <div
              key={s.id}
              className="agent-row"
              data-valid={s.valid}
              data-capability-id={s.id}
              data-highlight={highlightId === s.id ? "1" : undefined}
            >
              <div className="agent-row-main">
                <span className="agent-name">{s.name}</span>
                <span className="hint-line">
                  {s.valid
                    ? s.autoExtracted && !s.enabled
                      ? `自动提取 · 未启用${s.autoSource ? ` · ${s.autoSource}` : ""}`
                      : s.autoExtracted && s.enabled
                        ? `${s.description || "自动提取"} · 已用 ${s.autoUseCount ?? 0} 次`
                        : s.description
                    : "拒载"}
                </span>
              </div>
              <div className="agent-row-actions">
                {s.valid ? (
                  <>
                    <Button
                      variant="ghost"
                      size="xs"
                      disabled={busyId === s.id}
                      data-testid={`skill-preview-${s.id}`}
                      onClick={() => setPreviewId(s.id)}
                    >
                      预览
                    </Button>
                    <Button
                      variant={s.enabled ? "danger" : "secondary"}
                      size="xs"
                      disabled={busyId === s.id}
                      onClick={() => void toggle(s.id, !s.enabled)}
                    >
                      {s.enabled ? "停用" : "启用"}
                    </Button>
                    <Button
                      variant="ghost"
                      size="xs"
                      disabled={busyId === s.id}
                      onClick={async () => {
                        try {
                          await skillRemove(s.id);
                          await refresh();
                        } catch (e) {
                          setError(humanizeAgentError(e));
                        }
                      }}
                    >
                      删除
                    </Button>
                  </>
                ) : (
                  <span className="agent-invalid">
                    {s.errorCode === "skill_injection"
                      ? "试图改写人格边界，已拦截"
                      : s.errorCode === "skill_too_large"
                        ? "超出大小上限"
                        : "格式错误"}
                  </span>
                )}
              </div>
            </div>
          ))}
        </div>
      )}

      <p className="hint-line agent-section-foot">
        已启用 {enabledCount} 个 · 云端对话只注入名称与简介，正文按需
        skill_load；本地模式不加载技能。
      </p>

      <SkillPreviewDialog
        open={previewId !== null}
        id={previewId}
        onClose={() => setPreviewId(null)}
      />
      <SkillAddDialog
        open={addOpen}
        onClose={() => setAddOpen(false)}
        onChanged={() => void refresh()}
      />
    </div>
  );
}
