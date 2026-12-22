"use client";

// 关于与更新（plan-app-updater/v1）：手动检查；自动检查默认关。
import { useCallback, useEffect, useState } from "react";
import { PolicyControlRow } from "@/components/agent/PolicyControlRow";
import { Button } from "@/components/ui/Button";
import { IconButton } from "@/components/ui/IconButton";
import { CardHead } from "@/components/ui/CardHead";
import { Toggle } from "@/components/ui/Toggle";
import {
  checkForAppUpdate,
  clearPendingUpdate,
  downloadAndInstallPending,
  formatBytes,
  formatUpdateError,
  openReleasesPage,
  readAppVersion,
  relaunchApp,
  type AvailableUpdate,
  type UpdateProgress,
} from "@/lib/appUpdate";
import { inTauri } from "@/lib/tauriInvoke";
import { toast } from "@/lib/stores/uiStore";
import { useUpdatePrefsStore } from "@/lib/stores/useUpdatePrefsStore";
import { uiCard, hintLine, modelError } from "@/lib/uiText";

type Phase =
  | "idle"
  | "checking"
  | "up_to_date"
  | "available"
  | "downloading"
  | "installing"
  | "error";

export function UpdateCard() {
  const [version, setVersion] = useState<string>("…");
  const [phase, setPhase] = useState<Phase>("idle");
  const [available, setAvailable] = useState<AvailableUpdate | null>(null);
  const [progress, setProgress] = useState<UpdateProgress | null>(null);
  const [error, setError] = useState<string | null>(null);
  const autoCheck = useUpdatePrefsStore((s) => s.autoCheckOnLaunch);
  const setAutoCheck = useUpdatePrefsStore((s) => s.setAutoCheckOnLaunch);

  useEffect(() => {
    void readAppVersion().then(setVersion);
  }, []);

  const onCheck = useCallback(async () => {
    if (!inTauri) {
      toast("浏览器预览：后端未连接");
      return;
    }
    setPhase("checking");
    setError(null);
    setAvailable(null);
    setProgress(null);
    clearPendingUpdate();
    try {
      const next = await checkForAppUpdate();
      if (!next) {
        setPhase("up_to_date");
        toast("已是最新版本");
        return;
      }
      setAvailable(next);
      setPhase("available");
    } catch (e) {
      const msg = formatUpdateError(e);
      setError(msg);
      setPhase("error");
      toast(msg);
    }
  }, []);

  const onInstall = useCallback(async () => {
    if (!inTauri || !available) return;
    if (
      !window.confirm(
        `下载并安装 ${available.version}？安装完成后应用会重启。`,
      )
    ) {
      return;
    }
    setPhase("downloading");
    setError(null);
    setProgress({ downloaded: 0, total: null });
    try {
      await downloadAndInstallPending((p) => {
        setProgress(p);
        if (p.total != null && p.downloaded >= p.total) {
          setPhase("installing");
        }
      });
      setPhase("installing");
      toast("更新已安装，正在重启…");
      await relaunchApp();
    } catch (e) {
      const msg = formatUpdateError(e);
      setError(msg);
      setPhase("error");
      toast(msg);
    }
  }, [available]);

  const busy =
    phase === "checking" || phase === "downloading" || phase === "installing";

  const progressLabel = (() => {
    if (!progress) return null;
    if (progress.total != null && progress.total > 0) {
      const pct = Math.min(
        100,
        Math.round((progress.downloaded / progress.total) * 100),
      );
      return `${formatBytes(progress.downloaded)} / ${formatBytes(progress.total)}（${pct}%）`;
    }
    return `已下载 ${formatBytes(progress.downloaded)}`;
  })();

  return (
    <section
      className={uiCard}
      data-testid="update-card"
      aria-busy={busy || undefined}
    >
      <CardHead title="关于与更新" sub={`当前 ${version}`} />
      <p className={hintLine}>
        从 GitHub Releases 检查签名更新包。默认不自动联网；下载前需确认。
      </p>

      {phase === "up_to_date" ? (
        <p className={hintLine} role="status" data-testid="update-uptodate">
          已是最新版本
        </p>
      ) : null}

      {available && (phase === "available" || busy) ? (
        <div className={hintLine} data-testid="update-available" role="status">
          <p className="m-0 font-semibold text-ink">
            发现新版本 {available.version}
          </p>
          {available.notes ? (
            <p className="m-0 mt-1 line-clamp-4 whitespace-pre-wrap text-muted">
              {available.notes}
            </p>
          ) : null}
        </div>
      ) : null}

      {progressLabel &&
      (phase === "downloading" || phase === "installing") ? (
        <p className={hintLine} data-testid="update-progress" role="status">
          {phase === "installing" ? "正在安装…" : progressLabel}
        </p>
      ) : null}

      {error && phase === "error" ? (
        <p className={modelError} data-testid="update-error" role="alert">
          {error}
        </p>
      ) : null}

      <PolicyControlRow
        label="启动时检查更新"
        hint="仅通知，不自动安装。默认关闭，避免隐式联网。"
      >
        <Toggle
          checked={autoCheck}
          onCheckedChange={setAutoCheck}
          title="默认关闭，避免隐式联网"
          data-testid="update-auto-check"
          disabled={busy}
        />
      </PolicyControlRow>

      <PolicyControlRow label="版本操作" hint="从 GitHub Releases 拉取签名更新包；下载前需确认。">
        <div className="flex flex-wrap items-center justify-end gap-1.5">
        <Button
          variant="secondary"
          size="sm"
          disabled={busy}
          loading={phase === "checking"}
          onClick={() => void onCheck()}
          data-testid="update-check"
        >
          检查更新
        </Button>
        {available ? (
          <Button
            variant="primary"
            size="sm"
            disabled={busy}
            loading={phase === "downloading" || phase === "installing"}
            onClick={() => void onInstall()}
            data-testid="update-install"
          >
            下载并安装
          </Button>
        ) : null}
        <IconButton
          label="打开发布页"
          icon="external"
          disabled={busy}
          onClick={() => void openReleasesPage().catch(() => toast("无法打开浏览器"))}
          data-testid="update-open-releases"
        />
        </div>
      </PolicyControlRow>
    </section>
  );
}
