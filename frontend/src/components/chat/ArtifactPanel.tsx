"use client";

// 右侧产物面板：顶栏入口展开，列出当前会话已写入的文件。
import { useEffect } from "react";
import { SessionArtifacts } from "@/components/chat/SessionArtifacts";
import { cn } from "@/lib/cn";

const panelScrim =
  "fixed inset-0 z-[29] cursor-pointer border-0 bg-[rgba(20,24,34,0.22)] p-0";

const panelDock =
  "relative flex w-[280px] flex-none flex-col self-stretch overflow-hidden border-0 border-l border-solid border-line-soft bg-card";

const panelOverlay =
  "fixed bottom-0 right-0 top-0 z-[30] flex w-[min(calc(100%-48px),300px)] flex-col overflow-hidden border-0 border-l border-solid border-line bg-card shadow-[-8px_0_24px_rgba(20,24,34,0.1)]";

const panelHead =
  "flex h-touch flex-none items-center justify-between gap-s2 border-0 border-b border-solid border-line-soft px-s3";

const closeBtn =
  "grid h-touch w-touch flex-none cursor-pointer place-items-center rounded-[10px] border-0 bg-transparent text-muted hover:bg-accent-wash hover:text-ink focus-visible:text-ink focus-visible:outline-none focus-visible:shadow-focus [&_svg]:h-4 [&_svg]:w-4 [&_svg]:fill-none [&_svg]:stroke-current [&_svg]:stroke-[1.75] [&_svg]:[stroke-linecap:round]";

export interface ArtifactPanelProps {
  sessionId: string;
  wide: boolean;
  onClose: () => void;
}

export function ArtifactPanel({ sessionId, wide, onClose }: ArtifactPanelProps) {
  useEffect(() => {
    const onKey = (e: KeyboardEvent) => {
      if (e.key === "Escape") onClose();
    };
    window.addEventListener("keydown", onKey);
    return () => window.removeEventListener("keydown", onKey);
  }, [onClose]);

  return (
    <>
      {!wide ? (
        <button
          type="button"
          className={panelScrim}
          aria-label="关闭产物"
          onClick={onClose}
        />
      ) : null}
      <aside
        className={cn(wide ? panelDock : panelOverlay)}
        aria-label="本会话产物"
        data-testid="artifact-panel"
        data-layout={wide ? "dock" : "overlay"}
      >
        <header className={panelHead}>
          <h2 className="m-0 text-md font-semibold text-ink">产物</h2>
          <button type="button" className={closeBtn} aria-label="关闭产物" onClick={onClose}>
            <svg viewBox="0 0 24 24" aria-hidden="true">
              <line x1="6" y1="6" x2="18" y2="18" />
              <line x1="18" y1="6" x2="6" y2="18" />
            </svg>
          </button>
        </header>
        <div className="min-h-0 flex-1 overflow-y-auto px-s4 py-s4">
          <SessionArtifacts sessionId={sessionId} active />
        </div>
      </aside>
    </>
  );
}
