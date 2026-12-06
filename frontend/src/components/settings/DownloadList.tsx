"use client";

// 可下载模型区（spec-m1 §3）：进度条 / 取消 / 完成后由订阅侧移入已装。
// think_ok=false 的模型默认折叠进「更多」（qwen3:4b 思维链污染正文的教训）。
import { useState } from "react";
import { Button } from "@/components/ui/Button";
import { formatBytes } from "@/lib/format";
import { hintLine, tagRam, tagWarn } from "@/lib/uiText";
import type { CatalogRow, PullProgress } from "@/lib/types";
import {
  dlActions,
  dlBar,
  dlBarFill,
  dlInfo,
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

function DownloadRow({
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

  return (
    <div className={dlRow(!!active)}>
      <div className={dlInfo}>
        <p className={dlName}>
          {row.tag}
          {row.thinkOk ? null : <span className={tagWarn}>⚠ 思维链不可关</span>}
          {row.ramHint ? <span className={tagRam}>{row.ramHint}</span> : null}
        </p>
        <p className={dlMeta}>
          {row.sizeLabel} · {row.note}
          {pull?.status === "warn_disk" && " · 磁盘可能不够"}
        </p>
        {active && (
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
        )}
      </div>
      {active ? (
        <div className={dlActions}>
          <span className={dlPct}>{progressLabel(pull!)}</span>
          <Button variant="secondary" size="sm" onClick={onCancel}>
            取消
          </Button>
        </div>
      ) : (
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
    <div id="dl-list" className={dlList}>
      {primary.map((row, i) => (
        <DownloadRow
          key={row.tag}
          row={row}
          pull={pulls[row.tag]}
          busy={busy}
          emphasize={emphasizeFirst && i === 0}
          onDownload={onDownload}
          onCancel={onCancel}
        />
      ))}
      {more.length > 0 && (
        <>
          <Button
            variant="ghost"
            size="xs"
            className={moreToggle}
            aria-expanded={showMore}
            onClick={() => setShowMore((v) => !v)}
          >
            {showMore ? "▴ 收起" : `▾ 更多（${more.length}，含不推荐的模型）`}
          </Button>
          {showMore &&
            more.map((row) => (
              <DownloadRow
                key={row.tag}
                row={row}
                pull={pulls[row.tag]}
                busy={busy}
                emphasize={false}
                onDownload={onDownload}
                onCancel={onCancel}
              />
            ))}
        </>
      )}
    </div>
  );
}
