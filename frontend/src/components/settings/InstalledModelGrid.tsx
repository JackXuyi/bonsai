"use client";

// 已装模型 grid（spec-m1 §3）：点卡片即切换；sidecar 不可达时展示静态
// fallback（完整目录，只读灰显——不冒充「已装」）。
import { StatePanel } from "@/components/ui/StatePanel";
import { groupByVendor } from "@/lib/modelVendor";
import { ModelCard } from "./ModelCard";
import { ModelVendorBlock } from "./ModelVendorBlock";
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

function catalogMeta(catalog: CatalogRow[], name: string): CatalogRow | undefined {
  return catalog.find((c) => c.tag === name || `${c.tag}:latest` === name || c.tag === `${name}:latest`);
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
  if (fallback) {
    if (catalog.length === 0) {
      return (
        <StatePanel
          kind="empty"
          title="推荐目录为空"
          description="本地服务起来后可在此下载模型。"
        />
      );
    }
    const groups = groupByVendor(catalog, (row) => row.tag);
    return (
      <div className="flex flex-col gap-3">
        {groups.map((group) => (
          <ModelVendorBlock key={group.vendor} vendor={group.vendor}>
            <ul className={modelCardGrid} role="list">
              {group.items.map((c) => (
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
          </ModelVendorBlock>
        ))}
      </div>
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

  const groups = groupByVendor(installed, (row) => row.name);

  return (
    <div className="flex flex-col gap-3" data-testid="installed-models-grid">
      {groups.map((group) => (
        <ModelVendorBlock key={group.vendor} vendor={group.vendor}>
          <ul className={modelCardGrid} role="list">
            {group.items.map((row) => (
              <li key={row.name} className="min-w-0">
                <ModelCard
                  row={row}
                  meta={catalogMeta(catalog, row.name)}
                  active={row.name === activeName}
                  testing={testingId === `ollama:${row.name}`}
                  onPick={onPick}
                  onRemove={onRemove}
                />
              </li>
            ))}
          </ul>
        </ModelVendorBlock>
      ))}
    </div>
  );
}
