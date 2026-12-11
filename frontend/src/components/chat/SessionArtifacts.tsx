"use client";

// 会话抽屉「产物」小节（plan-task-delivery M2）：只读近期写路径。
import { useEffect, useState } from "react";
import {
  ArtifactDownloadButton,
  ArtifactNameButton,
  ArtifactOpenButtons,
  ArtifactPreviewButton,
  artifactErrText,
} from "@/components/chat/ArtifactActions";
import { artifactListSession } from "@/lib/commands";
import { inTauri } from "@/lib/tauriInvoke";
import type { Artifact } from "@/lib/types";
import {
  sessArtifacts,
  sessArtifactsActions,
  sessArtifactsEmpty,
  sessArtifactsList,
  sessArtifactsPath,
  sessArtifactsRow,
  sessArtifactsTitle,
} from "./sessionDrawerClasses";

export function SessionArtifacts({
  sessionId,
  active,
}: {
  sessionId: string;
  active: boolean;
}) {
  const [items, setItems] = useState<Artifact[]>([]);
  const [error, setError] = useState<string | null>(null);

  useEffect(() => {
    if (!active || !inTauri || !sessionId) {
      setItems([]);
      setError(null);
      return;
    }
    let cancelled = false;
    void artifactListSession(sessionId, 12)
      .then((rows) => {
        if (!cancelled) {
          setItems(rows);
          setError(null);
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
  }, [active, sessionId]);

  if (!active) return null;

  return (
    <div className={sessArtifacts} data-testid="session-artifacts">
      <p className={sessArtifactsTitle}>产物</p>
      {error ? (
        <p className={sessArtifactsEmpty} data-testid="session-artifacts-error">
          {error}
        </p>
      ) : items.length === 0 ? (
        <p className={sessArtifactsEmpty}>本会话还没有写入的文件。</p>
      ) : (
        <ul className={sessArtifactsList}>
          {items.map((a) => (
            <li key={`${a.created_at}:${a.path}`} className={sessArtifactsRow}>
              <span className={sessArtifactsPath} title={a.path}>
                <ArtifactNameButton path={a.path} />
              </span>
              <span className={sessArtifactsActions}>
                <ArtifactOpenButtons path={a.path} revealLabel="访达" />
                <ArtifactPreviewButton path={a.path} />
                <ArtifactDownloadButton path={a.path} />
              </span>
            </li>
          ))}
        </ul>
      )}
    </div>
  );
}
