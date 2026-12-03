"use client";

// 回合产物条（plan-task-delivery M2）：投影 task 写成功路径；系统应用打开。
import { useEffect, useState } from "react";
import {
  artifactListTask,
  artifactOpen,
  artifactReveal,
} from "@/lib/commands";
import { inTauri } from "@/lib/tauriInvoke";
import { toast, useUiStore } from "@/lib/stores/uiStore";
import type { Artifact } from "@/lib/types";

function basen(path: string): string {
  const parts = path.replace(/\\/g, "/").split("/");
  return parts[parts.length - 1] || path;
}

function errText(e: unknown): string {
  const raw = e instanceof Error ? e.message : String(e);
  return raw.includes(":") ? raw.split(":").slice(1).join(":") : raw;
}

export function ArtifactBar({ taskId }: { taskId: string }) {
  const [items, setItems] = useState<Artifact[] | null>(null);

  useEffect(() => {
    if (!inTauri || !taskId) {
      setItems([]);
      return;
    }
    let cancelled = false;
    void artifactListTask(taskId)
      .then((rows) => {
        if (!cancelled) setItems(rows);
      })
      .catch(() => {
        if (!cancelled) setItems([]);
      });
    return () => {
      cancelled = true;
    };
  }, [taskId]);

  if (!items || items.length === 0) {
    if (items === null) {
      return (
        <div className="artifact-bar" data-testid="artifact-bar">
          <p className="hint-line">产物加载中…</p>
        </div>
      );
    }
    return null;
  }

  async function onOpen(path: string) {
    try {
      await artifactOpen(path);
    } catch (e) {
      toast(errText(e) || "打不开这个文件");
    }
  }

  async function onReveal(path: string) {
    try {
      await artifactReveal(path);
    } catch (e) {
      toast(errText(e) || "无法在访达中显示");
    }
  }

  function onRevise(path: string) {
    useUiStore
      .getState()
      .setComposerPrefill(`按这个再改一版：${path}`);
  }

  return (
    <div className="artifact-bar" data-testid="artifact-bar">
      <p className="artifact-bar-title">本回合产物</p>
      <ul className="artifact-list">
        {items.map((a) => (
          <li key={`${a.op}:${a.path}`} className="artifact-row">
            <span className="artifact-path" title={a.path}>
              <span className="artifact-op">{a.op}</span>
              {basen(a.path)}
            </span>
            <span className="artifact-actions">
              <button type="button" onClick={() => void onOpen(a.path)}>
                打开
              </button>
              <button type="button" onClick={() => void onReveal(a.path)}>
                访达显示
              </button>
              <button type="button" onClick={() => onRevise(a.path)}>
                再改一版
              </button>
            </span>
          </li>
        ))}
      </ul>
    </div>
  );
}
