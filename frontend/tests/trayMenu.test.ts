import { beforeEach, describe, expect, it, vi } from "vitest";
import { applyTrayIntent, TRAY_BUSY_SWITCH } from "@/lib/trayMenu";
import { useChatStore } from "@/lib/stores/chatStore";
import { DEFAULT_SESSION_ID, useSessionStore } from "@/lib/stores/sessionStore";
import { useUiStore } from "@/lib/stores/uiStore";
import type { SessionRow } from "@/lib/types";

vi.mock("@/lib/tauriInvoke", () => ({
  inTauri: true,
  invokeWithTimeout: vi.fn(),
}));

vi.mock("@/lib/commands", () => ({
  sessionList: vi.fn(),
  sessionCreate: vi.fn(),
  sessionDelete: vi.fn(),
  sessionRename: vi.fn(),
  sessionArchive: vi.fn(),
  trayRefreshMenu: vi.fn().mockResolvedValue(undefined),
  trayTakeIntent: vi.fn(),
}));

import { sessionList } from "@/lib/commands";

const row = (id: string, archived = false): SessionRow => ({
  id,
  title: id,
  createdAt: "2026-12-01T10:00:00.000Z",
  updatedAt: "2026-12-01T10:00:00.000Z",
  archived,
  messageCount: 2,
  digest: null,
  digestUptoEventId: null,
});

beforeEach(() => {
  useChatStore.setState({ chatting: false });
  useSessionStore.setState({
    list: [row(DEFAULT_SESSION_ID), row("s-a")],
    currentId: DEFAULT_SESSION_ID,
    loaded: true,
    pending: false,
  });
  useUiStore.setState({ toasts: [] });
  vi.mocked(sessionList).mockResolvedValue([row(DEFAULT_SESSION_ID), row("s-a")]);
});

describe("applyTrayIntent", () => {
  it("切到指定会话并回到对话页", async () => {
    const navigate = vi.fn();
    await applyTrayIntent({ kind: "session", id: "s-a" }, navigate);
    expect(useSessionStore.getState().currentId).toBe("s-a");
    expect(navigate).toHaveBeenCalledWith("/");
  });

  it("一轮在飞时拒绝切换", async () => {
    useChatStore.setState({ chatting: true });
    const navigate = vi.fn();
    await applyTrayIntent({ kind: "session", id: "s-a" }, navigate);
    expect(useSessionStore.getState().currentId).toBe(DEFAULT_SESSION_ID);
    expect(navigate).not.toHaveBeenCalled();
    expect(useUiStore.getState().toasts.some((t) => t.text === TRAY_BUSY_SWITCH)).toBe(
      true,
    );
  });

  it("设置与关于走到对应路由", async () => {
    const navigate = vi.fn();
    await applyTrayIntent({ kind: "settings" }, navigate);
    expect(navigate).toHaveBeenCalledWith("/settings");
    await applyTrayIntent({ kind: "about" }, navigate);
    expect(navigate).toHaveBeenCalledWith("/settings?section=about&tab=update");
  });
});
