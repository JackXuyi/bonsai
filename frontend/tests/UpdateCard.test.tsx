import { beforeEach, describe, expect, it, vi } from "vitest";
import { fireEvent, render, screen, waitFor } from "@testing-library/react";

vi.hoisted(() => {
  Object.defineProperty(window, "__TAURI_INTERNALS__", {
    value: { invoke: () => Promise.resolve(null) },
    writable: true,
  });
});

const readAppVersion = vi.fn();
const checkForAppUpdate = vi.fn();
const downloadAndInstallPending = vi.fn();
const openReleasesPage = vi.fn();
const relaunchApp = vi.fn();
const clearPendingUpdate = vi.fn();

vi.mock("@/lib/appUpdate", () => ({
  readAppVersion: (...a: unknown[]) => readAppVersion(...a),
  checkForAppUpdate: (...a: unknown[]) => checkForAppUpdate(...a),
  downloadAndInstallPending: (...a: unknown[]) => downloadAndInstallPending(...a),
  openReleasesPage: (...a: unknown[]) => openReleasesPage(...a),
  relaunchApp: (...a: unknown[]) => relaunchApp(...a),
  clearPendingUpdate: (...a: unknown[]) => clearPendingUpdate(...a),
  formatBytes: (n: number) => `${n} B`,
  formatUpdateError: (e: unknown) =>
    e instanceof Error ? e.message : String(e ?? "err"),
  RELEASES_URL: "https://github.com/JackXuyi/bonsai/releases",
}));

vi.mock("@/lib/stores/uiStore", () => ({
  toast: vi.fn(),
}));

import { UpdateCard } from "@/components/settings/UpdateCard";
import { useUpdatePrefsStore } from "@/lib/stores/useUpdatePrefsStore";

beforeEach(() => {
  readAppVersion.mockReset();
  checkForAppUpdate.mockReset();
  downloadAndInstallPending.mockReset();
  openReleasesPage.mockReset();
  relaunchApp.mockReset();
  clearPendingUpdate.mockReset();
  readAppVersion.mockResolvedValue("0.2.0");
  checkForAppUpdate.mockResolvedValue(null);
  openReleasesPage.mockResolvedValue(undefined);
  useUpdatePrefsStore.setState({ autoCheckOnLaunch: false });
  localStorage.removeItem("bonsai-update-prefs");
});

describe("UpdateCard", () => {
  it("展示当前版本；自动检查默认关", async () => {
    render(<UpdateCard />);
    expect(await screen.findByTestId("update-card")).toBeTruthy();
    await waitFor(() => {
      expect(screen.getByText(/当前 0\.2\.0/)).toBeTruthy();
    });
    const toggle = screen.getByTestId("update-auto-check") as HTMLInputElement;
    expect(toggle.checked).toBe(false);
  });

  it("检查后无更新显示已是最新", async () => {
    checkForAppUpdate.mockResolvedValue(null);
    render(<UpdateCard />);
    fireEvent.click(screen.getByTestId("update-check"));
    expect(await screen.findByTestId("update-uptodate")).toBeTruthy();
  });

  it("发现更新后可点下载并安装", async () => {
    checkForAppUpdate.mockResolvedValue({
      version: "0.3.0",
      notes: "修了点东西",
      date: null,
    });
    downloadAndInstallPending.mockResolvedValue(undefined);
    relaunchApp.mockResolvedValue(undefined);
    vi.spyOn(window, "confirm").mockReturnValue(true);

    render(<UpdateCard />);
    fireEvent.click(screen.getByTestId("update-check"));
    expect(await screen.findByTestId("update-available")).toBeTruthy();
    expect(screen.getByText(/0\.3\.0/)).toBeTruthy();
    fireEvent.click(screen.getByTestId("update-install"));
    await waitFor(() => {
      expect(downloadAndInstallPending).toHaveBeenCalled();
      expect(relaunchApp).toHaveBeenCalled();
    });
  });

  it("打开发布页", async () => {
    render(<UpdateCard />);
    fireEvent.click(screen.getByRole("button", { name: "打开发布页" }));
    await waitFor(() => {
      expect(openReleasesPage).toHaveBeenCalled();
    });
  });
});
