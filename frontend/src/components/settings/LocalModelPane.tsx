"use client";

// 本地模型 pane（spec-m1 §3，从 ModelSection 抽出）：状态行 + 已装卡片 grid
// + 可下载卡片；空已装时下载区上移成主任务。
import { useState } from "react";
import { Button } from "@/components/ui/Button";
import { Dialog } from "@/components/ui/Dialog";
import { InlineAlert } from "@/components/ui/InlineAlert";
import { StatePanel } from "@/components/ui/StatePanel";
import { cn } from "@/lib/cn";
import { useLlmStore } from "@/lib/stores/llmStore";
import { hintLine, sectionLabel } from "@/lib/uiText";
import { InstalledModelGrid } from "./InstalledModelGrid";
import { DownloadList } from "./DownloadList";

export function LocalModelPane({
  mode = "all",
}: {
  /** all=原样；installed/download 供设置 L3 单挂 */
  mode?: "all" | "installed" | "download";
} = {}) {
  const {
    loaded,
    sidecarUp,
    installed,
    catalog,
    localModel,
    provider,
    testingId,
    pulls,
    lastError,
    activate,
    download,
    cancel,
    remove,
  } = useLlmStore();
  const [confirmTag, setConfirmTag] = useState<string | null>(null);
  const emptyInstalled = installed.length === 0;
  /** 空已装时把下载提到前面，当作首屏主任务 */
  const downloadFirst = sidecarUp && emptyInstalled;

  async function confirmRemove() {
    if (!confirmTag) return;
    const tag = confirmTag;
    setConfirmTag(null);
    await remove(tag);
  }

  const downloadBlock = sidecarUp ? (
    <div
      className={cn(
        "flex flex-col gap-1.5",
        downloadFirst &&
          "p-2.5 border border-[color-mix(in_srgb,var(--accent)_22%,transparent)] rounded-[12px] bg-[color-mix(in_srgb,var(--accent)_4%,transparent)]"
      )}
    >
      <p className={sectionLabel}>
        {downloadFirst ? "先下载一个模型" : "可下载"}
        <span className="font-normal"> · 并发 1 · Ollama registry</span>
      </p>
      <DownloadList
        catalog={catalog}
        installedNames={installed.map((m) => m.name)}
        pulls={pulls}
        onDownload={download}
        onCancel={cancel}
        emphasizeFirst={downloadFirst}
      />
    </div>
  ) : null;

  const installedBlock = (
    <div className="flex flex-col gap-1.5">
      <p className={sectionLabel}>已装 · {installed.length}</p>
      <InstalledModelGrid
        installed={installed}
        catalog={catalog}
        activeName={provider === "ollama" ? localModel : ""}
        testingId={testingId}
        fallback={!sidecarUp}
        emptyHint={
          downloadFirst
            ? "装好后会出现在这里，点卡片即可切换。"
            : "从下方目录下载一个，装好后点卡片即可切换。"
        }
        onPick={(tag) => void activate(tag)}
        onRemove={setConfirmTag}
      />
    </div>
  );

  return (
    <div className="flex flex-col gap-2.5">
      <div
        className="flex items-center gap-1.5 mb-1 text-[12px] leading-[1.45] text-muted"
        role="status"
        data-testid="local-model-status"
      >
        <span
          className={cn(
            "h-[7px] w-[7px] shrink-0 rounded-full",
            sidecarUp ? "bg-accent" : "bg-muted"
          )}
          aria-hidden="true"
        />
        {sidecarUp
          ? "本地服务就绪 · 127.0.0.1:11435"
          : "本地服务未就绪（模型不可切换）"}
      </div>
      {provider === "cloud" && (
        <p className={hintLine}>
          当前生效的是云端模型；点下面任一卡片会切回本地。
        </p>
      )}

      <InlineAlert data-testid="local-model-error">{lastError}</InlineAlert>

      {!loaded ? (
        <StatePanel
          kind="loading"
          title="正在读模型列表"
          description="本地服务与目录信息加载中。"
        />
      ) : mode === "installed" ? (
        <>
          {!sidecarUp && (
            <p className={hintLine}>
              本地服务起来后才能点选切换。
            </p>
          )}
          {installedBlock}
        </>
      ) : mode === "download" ? (
        <>
          {!sidecarUp && (
            <p className={hintLine}>
              下面是推荐目录（只读）。本地服务起来后才能下载。
            </p>
          )}
          {downloadBlock ?? (
            <p className={hintLine}>本地服务未就绪，暂无下载目录。</p>
          )}
        </>
      ) : (
        <>
          {!sidecarUp && (
            <p className={hintLine}>
              下面是推荐目录（只读）。本地服务起来后才能点选。
            </p>
          )}
          {downloadFirst ? (
            <>
              {downloadBlock}
              {installedBlock}
            </>
          ) : (
            <>
              {installedBlock}
              {downloadBlock}
            </>
          )}
        </>
      )}

      <Dialog
        open={!!confirmTag}
        onClose={() => setConfirmTag(null)}
        title={confirmTag ? `删掉 ${confirmTag}？` : "删除模型"}
        titleId="local-model-remove-title"
        description="模型文件会从磁盘删掉，下次要用得重新下。"
        actions={
          <>
            <Button variant="ghost" size="sm" onClick={() => setConfirmTag(null)}>
              算了
            </Button>
            <Button variant="danger" size="sm" onClick={() => void confirmRemove()}>
              删除
            </Button>
          </>
        }
      />
    </div>
  );
}
