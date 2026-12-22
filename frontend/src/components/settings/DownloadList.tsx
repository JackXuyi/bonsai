"use client";

// 可下载模型区（spec-m1 §3）：按公司分组平铺；进度条 / 取消 / 完成后由订阅侧移入已装。
import { IconButton } from "@/components/ui/IconButton";
import { formatBytes } from "@/lib/format";
import { groupByVendor } from "@/lib/modelVendor";
import { hintLine } from "@/lib/uiText";
import type { CatalogRow, PullProgress } from "@/lib/types";
import { ModelStatusMarks } from "./ModelStatusMarks";
import { ModelVendorBlock } from "./ModelVendorBlock";
import {
  dlActions,
  dlBar,
  dlBarFill,
  dlList,
  dlMeta,
  dlName,
  dlPct,
  dlRow,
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
  const detail = [row.note, pull?.status === "warn_disk" ? "磁盘可能不够" : null]
    .filter(Boolean)
    .join(" · ");

  return (
    <article
      className={dlRow(!!active)}
      data-testid="download-model-card"
      aria-labelledby={titleId}
      title={detail}
    >
      <div className="flex items-start justify-between gap-2">
        <h3 id={titleId} className={dlName} title={row.tag}>
          {row.tag}
        </h3>
        {active ? null : (
          <IconButton
            // 并发上限 1、不做队列（spec-m1）：忙时只灰掉下载，不伪造成排队。
            label={`下载 ${row.tag}`}
            icon="download"
            variant={emphasize && !busy ? "primary" : "secondary"}
            size="xs"
            disabled={busy}
            title={busy ? "已有下载进行中" : `下载 ${row.tag}`}
            onClick={() => onDownload(row.tag)}
          />
        )}
      </div>
      <div className="flex items-center justify-between gap-2">
        <p className={dlMeta}>{row.sizeLabel}</p>
        <ModelStatusMarks thinkOk={row.thinkOk} ramHint={row.ramHint} />
      </div>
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
  const candidates = catalog.filter(
    (c) => !installedNames.some((n) => n === c.tag || n === `${c.tag}:latest`),
  );
  const busy = Object.values(pulls).some(
    (p) => p.status === "pulling" || p.status === "warn_disk",
  );
  const firstRecommended = candidates.find((c) => c.recommended)?.tag;
  const groups = groupByVendor(candidates, (row) => row.tag);

  if (candidates.length === 0) {
    return <p className={hintLine}>推荐目录里的模型都装好了。</p>;
  }

  return (
    <div className="flex flex-col gap-3" data-testid="download-model-grid">
      {groups.map((group) => (
        <ModelVendorBlock key={group.vendor} vendor={group.vendor}>
          <ul className={dlList} role="list">
            {group.items.map((row) => (
              <li key={row.tag} className="min-w-0">
                <DownloadCard
                  row={row}
                  pull={pulls[row.tag]}
                  busy={busy}
                  emphasize={emphasizeFirst && row.tag === firstRecommended}
                  onDownload={onDownload}
                  onCancel={onCancel}
                />
              </li>
            ))}
          </ul>
        </ModelVendorBlock>
      ))}
    </div>
  );
}
