"use client";

// 已装模型 grid（spec-m1 §3）：点卡片即切换；sidecar 不可达时展示静态
// fallback（目录 recommended 项，只读灰显——不冒充「已装」）。
import { StatePanel } from "@/components/ui/StatePanel";
import { ModelCard } from "./ModelCard";
import type { CatalogRow, OllamaModelRow } from "@/lib/types";

interface InstalledModelGridProps {
  installed: OllamaModelRow[];
  catalog: CatalogRow[];
  activeName: string;
  testingId: string | null;
  fallback: boolean;
  onPick: (tag: string) => void;
  onRemove: (tag: string) => void;
}

export function InstalledModelGrid({
  installed,
  catalog,
  activeName,
  testingId,
  fallback,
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
      <div className="mgrid">
        {rows.map((c) => (
          <ModelCard
            key={c.tag}
            row={{ name: c.tag, sizeBytes: c.sizeBytes, modified: "" }}
            meta={c}
            active={false}
            testing={false}
            disabled
            onPick={() => {}}
            onRemove={() => {}}
          />
        ))}
      </div>
    );
  }

  if (installed.length === 0) {
    return (
      <div data-testid="installed-models-empty">
        <StatePanel
          kind="empty"
          title="还没有已装模型"
          description="从下方目录下载一个，装好后点卡片即可切换。"
        />
      </div>
    );
  }

  return (
    <div className="mgrid" data-testid="installed-models-grid">
      {installed.map((row) => (
        <ModelCard
          key={row.name}
          row={row}
          meta={byTag.get(row.name)}
          active={row.name === activeName}
          testing={testingId === `ollama:${row.name}`}
          onPick={onPick}
          onRemove={onRemove}
        />
      ))}
    </div>
  );
}
