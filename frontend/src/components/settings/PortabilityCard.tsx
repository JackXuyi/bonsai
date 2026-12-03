"use client";

// W3：本地 zip 导出/导入（密钥不进包；关系分默认关）。
import { useCallback, useEffect, useState } from "react";
import {
  portabilityExport,
  portabilityImport,
  portabilityPendingStatus,
} from "@/lib/commands";
import { inTauri } from "@/lib/tauriInvoke";
import { toast } from "@/lib/stores/uiStore";

export function PortabilityCard() {
  const [scores, setScores] = useState(false);
  const [busy, setBusy] = useState<"export" | "replace" | "merge" | null>(null);
  const [pending, setPending] = useState(false);

  const refreshPending = useCallback(async () => {
    if (!inTauri) {
      setPending(false);
      return;
    }
    try {
      const s = await portabilityPendingStatus();
      setPending(s.pending);
    } catch {
      setPending(false);
    }
  }, []);

  useEffect(() => {
    void refreshPending();
  }, [refreshPending]);

  async function onExport() {
    if (!inTauri) {
      toast("浏览器预览：后端未连接");
      return;
    }
    setBusy("export");
    try {
      const r = await portabilityExport({ relationshipScores: scores });
      toast(
        `已导出 ${Math.max(1, Math.round(r.byteSize / 1024))} KB${
          r.relationshipScores ? "（含关系逐日分）" : ""
        }`
      );
    } catch (e) {
      const msg = e instanceof Error ? e.message : String(e);
      if (!msg.includes("canceled")) toast(msg || "导出失败");
    } finally {
      setBusy(null);
    }
  }

  async function onImport(mode: "replace" | "merge") {
    if (!inTauri) {
      toast("浏览器预览：后端未连接");
      return;
    }
    if (
      mode === "replace" &&
      !window.confirm(
        "替换会在下次启动时覆盖本地库（会先留一份 .bak）。确定继续？"
      )
    ) {
      return;
    }
    setBusy(mode);
    try {
      const r = await portabilityImport(mode);
      toast(r.message);
      if (r.needsRestart) await refreshPending();
    } catch (e) {
      const msg = e instanceof Error ? e.message : String(e);
      if (!msg.includes("canceled")) toast(msg || "导入失败");
    } finally {
      setBusy(null);
    }
  }

  return (
    <section
      className="card"
      data-testid="portability-card"
      aria-busy={busy !== null || undefined}
    >
      <div className="card-head">
        <div className="card-titles">
          <span className="card-title">数据可携带</span>
          <span className="card-sub">本地 zip · 密钥不进包</span>
        </div>
      </div>
      <p className="hint-line">
        带走记忆、边界与人格称呼。云端 API Key 与 MCP 密钥永不导出。
      </p>
      {pending ? (
        <p
          className="hint-line"
          data-testid="portability-pending"
          role="status"
        >
          已有待应用的替换包——请完全退出后重新打开应用。
        </p>
      ) : null}
      <label className="tgl" title="默认不含逐日关系分">
        <input
          type="checkbox"
          checked={scores}
          onChange={(e) => setScores(e.target.checked)}
          data-testid="portability-scores"
          disabled={busy !== null}
        />
        <span className="master-label">导出时包含关系逐日分（二次确认）</span>
      </label>
      <div className="predict-row">
        <button
          type="button"
          className="chip"
          disabled={busy !== null}
          aria-busy={busy === "export" || undefined}
          onClick={() => void onExport()}
          data-testid="portability-export"
        >
          {busy === "export" ? "导出中…" : "导出 zip"}
        </button>
        <button
          type="button"
          className="chip"
          disabled={busy !== null}
          aria-busy={busy === "replace" || undefined}
          onClick={() => void onImport("replace")}
          data-testid="portability-replace"
        >
          {busy === "replace" ? "导入中…" : "导入并替换"}
        </button>
        <button
          type="button"
          className="chip"
          disabled={busy !== null}
          aria-busy={busy === "merge" || undefined}
          onClick={() => void onImport("merge")}
          data-testid="portability-merge"
        >
          {busy === "merge" ? "合并中…" : "仅合并偏好"}
        </button>
      </div>
    </section>
  );
}
