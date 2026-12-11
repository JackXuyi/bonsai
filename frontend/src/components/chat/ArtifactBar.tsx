"use client";

// 回合产物条（plan-task-delivery M2）：投影 task 写成功路径；系统应用打开。
import { useEffect, useState } from "react";
import {
  ArtifactDownloadButton,
  ArtifactNameButton,
  ArtifactOpenButtons,
  ArtifactPreviewButton,
  artifactErrText,
  artifactIconBtn,
} from "@/components/chat/ArtifactActions";
import { artifactListTask } from "@/lib/commands";
import { inTauri } from "@/lib/tauriInvoke";
import { useUiStore } from "@/lib/stores/uiStore";
import type { Artifact } from "@/lib/types";
import { hintLine } from "@/lib/uiText";
import {
  artifactActions,
  artifactBar,
  artifactBarTitle,
  artifactList,
  artifactOp,
  artifactPath,
  artifactRow,
} from "./composerClasses";

export function ArtifactBar({ taskId }: { taskId: string }) {
  const [items, setItems] = useState<Artifact[] | null>(null);
  const [error, setError] = useState<string | null>(null);

  useEffect(() => {
    if (!inTauri || !taskId) {
      setItems([]);
      setError(null);
      return;
    }
    let cancelled = false;
    void artifactListTask(taskId)
      .then((rows) => {
        if (!cancelled) {
          setItems(rows);
          setError(null);
          const open = useUiStore.getState().artifactPreviewPath;
          if (open && rows.some((a) => a.path === open)) {
            useUiStore.getState().bumpArtifactPreview(open);
          }
        }
      })
      .catch((e) => {
        if (!cancelled) {
          setItems([]);
          setError(artifactErrText(e) || "产物列表加载失败");
        }
      });
    return () => {
      cancelled = true;
    };
  }, [taskId]);

  if (error) {
    return (
      <div className={artifactBar} data-testid="artifact-bar">
        <p className={hintLine} data-testid="artifact-error">
          {error}
        </p>
      </div>
    );
  }

  if (!items || items.length === 0) {
    if (items === null) {
      return (
        <div className={artifactBar} data-testid="artifact-bar">
          <p className={hintLine}>产物加载中…</p>
        </div>
      );
    }
    return null;
  }

  function onRevise(path: string) {
    useUiStore.getState().setComposerPrefill(`按这个再改一版：${path}`);
  }

  return (
    <div className={artifactBar} data-testid="artifact-bar">
      <p className={artifactBarTitle}>本回合产物</p>
      <ul className={artifactList}>
        {items.map((a) => (
          <li key={`${a.op}:${a.path}`} className={artifactRow}>
            <span className={artifactPath} title={a.path}>
              <span className={artifactOp}>{a.op}</span>
              <ArtifactNameButton path={a.path} />
            </span>
            <span className={artifactActions}>
              <ArtifactOpenButtons path={a.path} revealLabel="访达显示" />
              <ArtifactPreviewButton path={a.path} />
              <ArtifactDownloadButton path={a.path} />
              <button
                type="button"
                className={artifactIconBtn}
                aria-label="再改一版"
                title="再改一版"
                onClick={() => onRevise(a.path)}
              >
                <svg viewBox="0 0 24 24" aria-hidden="true">
                  <path d="M12 20h9" />
                  <path d="M16.5 3.5a2.1 2.1 0 0 1 3 3L7 19l-4 1 1-4z" />
                </svg>
              </button>
            </span>
          </li>
        ))}
      </ul>
    </div>
  );
}
