// 会话索引的纯函数（plan-context.md §8 列表行）：显示名兜底、相对日、分组。
import { afterEach, describe, expect, it, vi } from "vitest";
import {
  DEFAULT_SESSION_ID,
  NEW_SESSION_TITLE,
  dayLabel,
  resolveRememberedSession,
  sessionHasContent,
  sessionTitle,
  splitSessions,
  useSessionStore,
} from "@/lib/stores/sessionStore";
import type { SessionRow } from "@/lib/types";

const ipc = vi.hoisted(() => ({
  tauri: false,
  fail: false,
  rows: [] as SessionRow[],
}));

vi.mock("@/lib/tauriInvoke", () => ({
  get inTauri() {
    return ipc.tauri;
  },
  invokeWithTimeout: vi.fn(),
}));

vi.mock("@/lib/commands", () => ({
  sessionList: () =>
    ipc.fail ? Promise.reject(new Error("list down")) : Promise.resolve(ipc.rows),
  sessionCreate: vi.fn(),
  sessionDelete: vi.fn(),
  sessionRename: vi.fn(),
  sessionArchive: vi.fn(),
  trayRefreshMenu: vi.fn().mockResolvedValue(undefined),
}));

const row = (id: string, archived = false): SessionRow => ({
  id,
  title: id,
  createdAt: "2026-11-01T10:00:00.000Z",
  updatedAt: "2026-11-01T10:00:00.000Z",
  archived,
  messageCount: 0,
  digest: null,
  digestUptoEventId: null,
});

describe("sessionTitle", () => {
  it("空标题 / 纯空白 / 行不存在都兜「新对话」", () => {
    expect(sessionTitle({ title: "" })).toBe(NEW_SESSION_TITLE);
    expect(sessionTitle({ title: "   \n " })).toBe(NEW_SESSION_TITLE);
    expect(sessionTitle(undefined)).toBe(NEW_SESSION_TITLE);
  });

  it("有标题就去空白原样用（后端已截断，不再二次加工）", () => {
    expect(sessionTitle({ title: "  封窗报价  " })).toBe("封窗报价");
  });
});

describe("dayLabel", () => {
  const now = new Date("2026-11-23T22:00:00");

  it("今天 / 昨天 / 更早（MM-DD）", () => {
    expect(dayLabel(new Date("2026-11-23T08:00:00").toISOString(), now)).toBe("今天");
    expect(dayLabel(new Date("2026-11-22T23:00:00").toISOString(), now)).toBe("昨天");
    expect(dayLabel(new Date("2026-11-05T12:00:00").toISOString(), now)).toBe("11-05");
  });

  it("跨月跨年按日历日算，不按 24 小时算", () => {
    const nye = new Date("2026-01-01T00:30:00");
    expect(dayLabel(new Date("2025-12-31T23:00:00").toISOString(), nye)).toBe("昨天");
  });

  it("坏时间戳返回空串（不渲染 NaN）", () => {
    expect(dayLabel("not-a-date", now)).toBe("");
  });
});

describe("sessionHasContent", () => {
  it("0 条不进左侧列表，写过对话才算", () => {
    expect(sessionHasContent(row("empty"))).toBe(false);
    expect(sessionHasContent({ ...row("used"), messageCount: 1 })).toBe(true);
  });
});

describe("splitSessions", () => {
  it("按 archived 分组，且保持后端给的顺序（已是最新在前）", () => {
    const list = [row("a"), row("b", true), row("c")];
    const { active, archived } = splitSessions(list);
    expect(active.map((r) => r.id)).toEqual(["a", "c"]);
    expect(archived.map((r) => r.id)).toEqual(["b"]);
  });
});

describe("resolveRememberedSession", () => {
  const list = [row(DEFAULT_SESSION_ID), row("s-a", true)];

  it("还在列表里（含归档）就留着", () => {
    expect(resolveRememberedSession(list, "s-a")).toBe("s-a");
    expect(resolveRememberedSession(list, "  s-a  ")).toBe("s-a");
  });

  it("空 id / 已删除 / 空白都回到默认会话", () => {
    expect(resolveRememberedSession(list, "")).toBe(DEFAULT_SESSION_ID);
    expect(resolveRememberedSession(list, "   ")).toBe(DEFAULT_SESSION_ID);
    expect(resolveRememberedSession(list, "gone")).toBe(DEFAULT_SESSION_ID);
    expect(resolveRememberedSession([], "s-a")).toBe(DEFAULT_SESSION_ID);
  });
});

describe("currentId 持久化", () => {
  afterEach(() => {
    ipc.tauri = false;
    ipc.fail = false;
    ipc.rows = [];
    useSessionStore.setState({
      list: [],
      currentId: DEFAULT_SESSION_ID,
      loaded: false,
      pending: false,
    });
  });

  it("切换会话后写入本地，下次读回的是这次的选择", () => {
    useSessionStore.getState().switchTo("s-keep");
    const raw = localStorage.getItem("bonsai-current-session");
    expect(raw).toBeTruthy();
    const saved = JSON.parse(raw!) as { state: { currentId: string } };
    expect(saved.state.currentId).toBe("s-keep");
  });

  it("列表回来后，记住的会话还在就留下，不在就回到默认", async () => {
    ipc.tauri = true;
    ipc.rows = [row(DEFAULT_SESSION_ID), row("s-a")];
    useSessionStore.setState({ currentId: "s-a", list: [], loaded: false });
    await useSessionStore.getState().load();
    expect(useSessionStore.getState().currentId).toBe("s-a");

    useSessionStore.setState({ currentId: "gone" });
    await useSessionStore.getState().load();
    expect(useSessionStore.getState().currentId).toBe(DEFAULT_SESSION_ID);
  });

  it("列表读失败时不改掉记住的会话", async () => {
    ipc.tauri = true;
    ipc.fail = true;
    useSessionStore.setState({ currentId: "s-keep", list: [], loaded: false });
    await useSessionStore.getState().load();
    expect(useSessionStore.getState().currentId).toBe("s-keep");
    expect(useSessionStore.getState().loaded).toBe(true);
  });
});
