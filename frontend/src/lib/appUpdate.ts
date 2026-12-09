// 应用升级封装（plan-app-updater/v1）：检查/下载走官方插件，不经 WebView fetch。
import { getVersion } from "@tauri-apps/api/app";
import { check, type DownloadEvent, type Update } from "@tauri-apps/plugin-updater";
import { relaunch } from "@tauri-apps/plugin-process";
import { inTauri, invokeWithTimeout } from "./tauriInvoke";

export const RELEASES_URL = "https://github.com/JackXuyi/bonsai/releases";

export type AvailableUpdate = {
  version: string;
  notes: string | null;
  date: string | null;
};

export type UpdateProgress = {
  downloaded: number;
  total: number | null;
};

export function formatBytes(n: number): string {
  if (!Number.isFinite(n) || n < 0) return "—";
  if (n < 1024) return `${Math.round(n)} B`;
  if (n < 1024 * 1024) return `${(n / 1024).toFixed(1)} KB`;
  return `${(n / (1024 * 1024)).toFixed(1)} MB`;
}

export function formatUpdateError(err: unknown): string {
  const s = err instanceof Error ? err.message : String(err ?? "");
  const lower = s.toLowerCase();
  if (!s.trim()) return "检查更新失败";
  if (
    lower.includes("network") ||
    lower.includes("dns") ||
    lower.includes("timed out") ||
    lower.includes("timeout")
  ) {
    return "网络不通，稍后再试或打开发布页手动下载";
  }
  if (lower.includes("signature") || lower.includes("minisign")) {
    return "更新包签名校验失败，已拒绝安装";
  }
  if (lower.includes("cancel")) return "已取消";
  return s.length > 160 ? `${s.slice(0, 157)}…` : s;
}

/** 最近一次 check 的句柄，供下载安装复用，避免二次竞态。 */
let pendingUpdate: Update | null = null;

export function clearPendingUpdate(): void {
  pendingUpdate = null;
}

export async function readAppVersion(): Promise<string> {
  if (!inTauri) return "预览";
  try {
    return await getVersion();
  } catch {
    return "未知";
  }
}

export async function checkForAppUpdate(): Promise<AvailableUpdate | null> {
  if (!inTauri) {
    throw new Error("浏览器预览：后端未连接");
  }
  pendingUpdate = null;
  const update = await check();
  if (!update) return null;
  pendingUpdate = update;
  return {
    version: update.version,
    notes: update.body ?? null,
    date: update.date ?? null,
  };
}

export async function downloadAndInstallPending(
  onProgress?: (p: UpdateProgress) => void,
): Promise<void> {
  if (!inTauri) {
    throw new Error("浏览器预览：后端未连接");
  }
  const update = pendingUpdate ?? (await check());
  if (!update) {
    throw new Error("没有可安装的更新");
  }
  pendingUpdate = update;
  let downloaded = 0;
  let total: number | null = null;
  await update.downloadAndInstall((event: DownloadEvent) => {
    switch (event.event) {
      case "Started":
        total = event.data.contentLength ?? null;
        downloaded = 0;
        onProgress?.({ downloaded, total });
        break;
      case "Progress":
        downloaded += event.data.chunkLength;
        onProgress?.({ downloaded, total });
        break;
      case "Finished":
        onProgress?.({ downloaded, total });
        break;
      default:
        break;
    }
  });
  pendingUpdate = null;
}

export async function relaunchApp(): Promise<void> {
  if (!inTauri) return;
  await relaunch();
}

export async function openReleasesPage(): Promise<void> {
  if (!inTauri) {
    if (typeof window !== "undefined") {
      window.open(RELEASES_URL, "_blank", "noopener,noreferrer");
    }
    return;
  }
  await invokeWithTimeout("open_releases_page");
}

/** 启动静默检查：有更新返回摘要；无更新/失败返回 null（不抛）。 */
export async function silentCheckAvailable(): Promise<AvailableUpdate | null> {
  if (!inTauri) return null;
  try {
    return await checkForAppUpdate();
  } catch {
    return null;
  }
}
