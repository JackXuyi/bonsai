"use client";

// 已装模型 grid（spec-m1 §3）：点卡片即切换；sidecar 不可达时展示静态
// fallback（目录 recommended 项，只读灰显——不冒充「已装」）。
import { StatePanel } from "@/components/ui/StatePanel";
import { ModelCard } from "./ModelCard";
import { modelCardGrid } from "./settingsClasses";
import type { CatalogRow, OllamaModelRow } from "@/lib/types";

interface InstalledModelGridProps {
  installed: OllamaModelRow[];
  catalog: CatalogRow[];
  activeName: string;
  testingId: string | null;
  fallback: boolean;
  /** 空态说明：下载区在上方时用「上方」，否则「下方」 */
  emptyHint?: string;
  onPick: (tag: string) => void;
  onRemove: (tag: string) => void;
}

export function InstalledModelGrid({
  installed,
  catalog,
  activeName,
  testingId,
  fallback,
  emptyHint = "从下方目录下载一个，装好后点卡片即可切换。",
  onPick,
  onRemove,
}: InstalledModelGridProps) {
  const byTag = new Map(catalog.map((c) => [c.tag, c]));

  if (fallback) {
    const rows = catalog.filter((c) => c.recommended);
    if (rows.length === 0) {
      return (
        <StatePanel
          kind="empty"
          title="推荐目录为空"
          description="本地服务起来后可在此下载模型。"
        />
      );
    }
    return (
      <ul className={modelCardGrid} role="list">
        {rows.map((c) => (
          <li key={c.tag} className="min-w-0">
            <ModelCard
              row={{ name: c.tag, sizeBytes: c.sizeBytes, modified: "" }}
              meta={c}
              active={false}
              testing={false}
              disabled
              onPick={() => {}}
              onRemove={() => {}}
            />
          </li>
        ))}
      </ul>
    );
  }

  if (installed.length === 0) {
    return (
      <p
        className="m-0 px-2.5 py-2 text-[12px] leading-normal text-muted rounded-sm border border-dashed border-line bg-bg-sunk"
        data-testid="installed-models-empty"
      >
        还没有已装模型。{emptyHint}
      </p>
    );
  }

  return (
    <ul className={modelCardGrid} role="list" data-testid="installed-models-grid">
      {installed.map((row) => (
        <li key={row.name} className="min-w-0">
          <ModelCard
            row={row}
            meta={byTag.get(row.name)}
            active={row.name === activeName}
            testing={testingId === `ollama:${row.name}`}
            onPick={onPick}
            onRemove={onRemove}
          />
        </li>
      ))}
    </ul>
  );
}
