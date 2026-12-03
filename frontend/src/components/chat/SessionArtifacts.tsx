"use client";

// 会话抽屉「产物」小节（plan-task-delivery M2）：只读近期写路径。
import { useEffect, useState } from "react";
import { artifactListSession, artifactOpen, artifactReveal } from "@/lib/commands";
import { inTauri } from "@/lib/tauriInvoke";
import { toast } from "@/lib/stores/uiStore";
import type { Artifact } from "@/lib/types";

function basen(path: string): string {
  const parts = path.replace(/\\/g, "/").split("/");
  return parts[parts.length - 1] || path;
}

function errText(e: unknown): string {
  const raw = e instanceof Error ? e.message : String(e);
  return raw.includes(":") ? raw.split(":").slice(1).join(":") : raw;
}

export function SessionArtifacts({
  sessionId,
  active,
}: {
  sessionId: string;
  active: boolean;
}) {
  const [items, setItems] = useState<Artifact[]>([]);

  useEffect(() => {
    if (!active || !inTauri || !sessionId) {
      setItems([]);
      return;
    }
    let cancelled = false;
    void artifactListSession(sessionId, 12)
      .then((rows) => {
        if (!cancelled) setItems(rows);
      })
      .catch(() => {
        if (!cancelled) setItems([]);
      });
    return () => {
      cancelled = true;
    };
  }, [active, sessionId]);

  if (!active) return null;

  return (
    <div className="sess-artifacts" data-testid="session-artifacts">
      <p className="sess-artifacts-title">产物</p>
      {items.length === 0 ? (
        <p className="sess-artifacts-empty">本会话还没有写入的文件。</p>
      ) : (
        <ul className="sess-artifacts-list">
          {items.map((a) => (
            <li key={`${a.created_at}:${a.path}`} className="sess-artifacts-row">
              <span className="sess-artifacts-path" title={a.path}>
                {basen(a.path)}
              </span>
              <span className="sess-artifacts-actions">
                <button
                  type="button"
                  onClick={() =>
                    void artifactOpen(a.path).catch((e) =>
                      toast(errText(e) || "打不开")
                    )
                  }
                >
                  打开
                </button>
                <button
                  type="button"
                  onClick={() =>
                    void artifactReveal(a.path).catch((e) =>
                      toast(errText(e) || "无法显示")
                    )
                  }
                >
                  访达
                </button>
              </span>
            </li>
          ))}
        </ul>
      )}
    </div>
  );
}
