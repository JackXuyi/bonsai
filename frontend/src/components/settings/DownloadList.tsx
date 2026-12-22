"use client";

// 可下载模型区（spec-m1 §3）：进度条 / 取消 / 完成后由订阅侧移入已装。
// think_ok=false 的模型默认折叠进「更多」（qwen3:4b 思维链污染正文的教训）。
import { useState } from "react";
import { Button } from "@/components/ui/Button";
import { IconButton } from "@/components/ui/IconButton";
import { formatBytes } from "@/lib/format";
import { hintLine, tagRam, tagWarn } from "@/lib/uiText";
import type { CatalogRow, PullProgress } from "@/lib/types";
import {
  dlActions,
  dlBar,
  dlBarFill,
  dlList,
  dlMeta,
  dlName,
  dlPct,
  dlRow,
  moreToggle,
} from "./settingsClasses";

interface DownloadListProps {
  catalog: CatalogRow[];
  installedNames: string[];
  pulls: Record<string, PullProgress>;
  onDownload: (tag: string) => void;
  onCancel: () => void;
  /** 空已装时强化首个推荐下载按钮 */
  emphasizeFirst?: boolean;
}

function progressLabel(pull: PullProgress): string {
  const done = formatBytes(pull.completed);
  if (pull.total > 0) return `${done} / ${formatBytes(pull.total)}`;
  if (pull.completed > 0) return `${done} · 下载中…`;
  return "下载中…";
}

function DownloadCard({
  row,
  pull,
  busy,
  emphasize,
  onDownload,
  onCancel,
}: {
  row: CatalogRow;
  pull?: PullProgress;
  busy: boolean;
  emphasize: boolean;
  onDownload: (tag: string) => void;
  onCancel: () => void;
}) {
  const active = pull && (pull.status === "pulling" || pull.status === "warn_disk");
  const percent = pull?.percent ?? 0;
  const indeterminate = !!active && !(pull && pull.total > 0 && percent > 0);
  const titleId = `dl-card-${row.tag}`;

  return (
    <article className={dlRow(!!active)} data-testid="download-model-card" aria-labelledby={titleId}>
      <div className="flex items-start justify-between gap-2">
        <h3 id={titleId} className={dlName} title={row.tag}>
          {row.tag}
        </h3>
        {active ? null : (
          <Button
            // 并发上限 1、不做队列（spec-m1）：忙时只灰掉「下载」，不伪造成排队。
            variant={emphasize && !busy ? "primary" : "secondary"}
            size="sm"
            disabled={busy}
            title={busy ? "已有下载进行中" : undefined}
            onClick={() => onDownload(row.tag)}
          >
            下载
          </Button>
        )}
      </div>
      <p className={dlMeta} title={`${row.sizeLabel} · ${row.note}`}>
        {row.sizeLabel} · {row.note}
        {pull?.status === "warn_disk" && " · 磁盘可能不够"}
      </p>
      {row.thinkOk && !row.ramHint ? null : (
        <div className="flex flex-wrap items-center gap-1">
          {row.thinkOk ? null : <span className={tagWarn}>⚠ 思维链不可关</span>}
          {row.ramHint ? <span className={tagRam}>{row.ramHint}</span> : null}
        </div>
      )}
      {active ? (
        <>
          <div
            className={dlBar(indeterminate)}
            role="progressbar"
            aria-valuenow={indeterminate ? undefined : percent}
            aria-valuemin={0}
            aria-valuemax={100}
            aria-label={indeterminate ? "下载中" : `已下载 ${percent}%`}
          >
            {/* 动态宽度：确定进度百分比；不确定态用 animate-dl-indeterminate */}
            <i
              className={dlBarFill(indeterminate)}
              style={{ width: indeterminate ? undefined : `${percent}%` }}
            />
          </div>
          <div className={dlActions}>
            <span className={dlPct}>{progressLabel(pull!)}</span>
            <IconButton
              label="取消"
              icon="close"
              variant="secondary"
              onClick={onCancel}
            />
          </div>
        </>
      ) : null}
    </article>
  );
}

export function DownloadList({
  catalog,
  installedNames,
  pulls,
  onDownload,
  onCancel,
  emphasizeFirst = false,
}: DownloadListProps) {
  const [showMore, setShowMore] = useState(false);

  const candidates = catalog.filter(
    (c) => !installedNames.some((n) => n === c.tag || n === `${c.tag}:latest`),
  );
  const primary = candidates.filter((c) => c.recommended);
  const more = candidates.filter((c) => !c.recommended);
  const busy = Object.values(pulls).some(
    (p) => p.status === "pulling" || p.status === "warn_disk",
  );

  if (candidates.length === 0) {
    return <p className={hintLine}>推荐目录里的模型都装好了。</p>;
  }

  return (
    <ul id="dl-list" className={dlList} role="list" data-testid="download-model-grid">
      {primary.map((row, i) => (
        <li key={row.tag} className="min-w-0">
          <DownloadCard
            row={row}
            pull={pulls[row.tag]}
            busy={busy}
            emphasize={emphasizeFirst && i === 0}
            onDownload={onDownload}
            onCancel={onCancel}
          />
        </li>
      ))}
      {more.length > 0 && (
        <>
          <li className="col-span-full">
            <Button
              variant="ghost"
              size="xs"
              className={moreToggle}
              aria-expanded={showMore}
              onClick={() => setShowMore((v) => !v)}
            >
              {showMore ? "▴ 收起" : `▾ 更多（${more.length}，含不推荐的模型）`}
            </Button>
          </li>
          {showMore &&
            more.map((row) => (
              <li key={row.tag} className="min-w-0">
                <DownloadCard
                  row={row}
                  pull={pulls[row.tag]}
                  busy={busy}
                  emphasize={false}
                  onDownload={onDownload}
                  onCancel={onCancel}
                />
              </li>
            ))}
        </>
      )}
    </ul>
  );
}
