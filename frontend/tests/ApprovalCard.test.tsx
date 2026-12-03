import { beforeEach, describe, expect, it, vi } from "vitest";
import { act, fireEvent, render, screen, waitFor } from "@testing-library/react";

import { InlineApprovalBar } from "@/components/agent/InlineApprovalBar";

const replyMock = vi.fn();
const setRunModeMock = vi.fn();
const loadSessionsMock = vi.fn(async () => undefined);
const prefillMock = vi.fn();
let emit: ((p: unknown) => void) | null = null;

vi.hoisted(() => {
  Object.defineProperty(window, "__TAURI_INTERNALS__", {
    value: { invoke: () => Promise.resolve(null) },
    writable: true,
  });
});

vi.mock("@/lib/commands", async (importOriginal) => {
  const orig = await importOriginal<typeof import("@/lib/commands")>();
  return {
    ...orig,
    mcpApprovalReply: (id: number, allow: boolean, scope?: string) =>
      replyMock(id, allow, scope ?? "once"),
    sessionSetRunMode: (sessionId: string, mode: string) =>
      setRunModeMock(sessionId, mode),
  };
});

vi.mock("@/lib/stores/sessionStore", () => ({
  useSessionStore: Object.assign(
    (sel: (s: { currentId: string }) => unknown) => sel({ currentId: "s1" }),
    {
      getState: () => ({
        currentId: "s1",
        load: () => loadSessionsMock(),
      }),
    }
  ),
}));

vi.mock("@/lib/stores/uiStore", async (importOriginal) => {
  const orig = await importOriginal<typeof import("@/lib/stores/uiStore")>();
  return {
    ...orig,
    useUiStore: Object.assign(
      (sel: (s: { setComposerPrefill: (t: string | null) => void }) => unknown) =>
        sel({ setComposerPrefill: prefillMock }),
      {
        getState: () => ({ setComposerPrefill: prefillMock }),
      }
    ),
  };
});

vi.mock("@/lib/tauriListen", async (importOriginal) => {
  const orig = await importOriginal<typeof import("@/lib/tauriListen")>();
  return {
    ...orig,
    useTauriEvent: <T,>(_event: string, handler: (p: T) => void) => {
      emit = handler as (p: unknown) => void;
    },
  };
});

function request(over: Record<string, unknown> = {}) {
  return {
    id: 7,
    tool: "weather",
    source: "本地天气",
    remote: true,
    argsSummary: '{"city":"杭州"}',
    ...over,
  };
}

beforeEach(() => {
  replyMock.mockReset();
  replyMock.mockResolvedValue(true);
  setRunModeMock.mockReset();
  setRunModeMock.mockResolvedValue(undefined);
  loadSessionsMock.mockReset();
  prefillMock.mockReset();
  emit = null;
});

describe("InlineApprovalBar", () => {
  it("无事件时不渲染（auto 模式零开销）", () => {
    render(<InlineApprovalBar />);
    expect(screen.queryByTestId("approval-card")).toBeNull();
  });

  it("onActiveChange：出现/关闭待批时通知（供 Composer 藏 ChatPet）", async () => {
    const onActive = vi.fn();
    const { unmount } = render(<InlineApprovalBar onActiveChange={onActive} />);
    expect(onActive).toHaveBeenCalledWith(false);
    act(() => emit?.(request()));
    await screen.findByTestId("approval-card");
    expect(onActive).toHaveBeenCalledWith(true);
    fireEvent.click(screen.getByText("允许本次"));
    await waitFor(() => expect(screen.queryByTestId("approval-card")).toBeNull());
    expect(onActive).toHaveBeenCalledWith(false);
    unmount();
    expect(onActive).toHaveBeenLastCalledWith(false);
  });

  it("事件到达 → 非模态条并标注远程/参数摘要", async () => {
    render(<InlineApprovalBar />);
    act(() => emit?.(request()));
    const card = await screen.findByTestId("approval-card");
    expect(card).toBeTruthy();
    expect(card.getAttribute("aria-modal")).toBeNull();
    const text = card.textContent ?? "";
    expect(text).toContain("weather");
    expect(text).toContain("参数会出设备");
    expect(text).toMatch(/秒内不回应视为拒绝/);
    expect(text).toContain("杭州");
  });

  it("允许 → 回执 id+allow=true+once，卡片关闭", async () => {
    render(<InlineApprovalBar />);
    act(() => emit?.(request()));
    fireEvent.click(await screen.findByText("允许本次"));
    await waitFor(() => expect(replyMock).toHaveBeenCalledWith(7, true, "once"));
    await waitFor(() => expect(screen.queryByTestId("approval-card")).toBeNull());
  });

  it("本会话允许 → scope=session", async () => {
    render(<InlineApprovalBar />);
    act(() => emit?.(request()));
    fireEvent.click(await screen.findByText("本会话允许"));
    await waitFor(() => expect(replyMock).toHaveBeenCalledWith(7, true, "session"));
  });

  it("拒绝 → 回执 allow=false", async () => {
    render(<InlineApprovalBar />);
    act(() => emit?.(request()));
    fireEvent.click(await screen.findByText("拒绝"));
    await waitFor(() => expect(replyMock).toHaveBeenCalledWith(7, false, "once"));
  });

  it("Esc → 拒绝", async () => {
    render(<InlineApprovalBar />);
    act(() => emit?.(request()));
    await screen.findByText("允许本次");
    act(() => {
      window.dispatchEvent(new KeyboardEvent("keydown", { key: "Escape" }));
    });
    await waitFor(() => expect(replyMock).toHaveBeenCalledWith(7, false, "once"));
  });

  it("参数摘要按键值行展示（可读）", async () => {
    render(<InlineApprovalBar />);
    act(() =>
      emit?.(
        request({
          tool: "fs_write",
          argsSummary: "路径：/tmp/a.md\n内容预览：hello",
        }),
      ),
    );
    const args = await screen.findByTestId("tool-args");
    expect(args.textContent).toContain("路径");
    expect(args.textContent).toContain("/tmp/a.md");
    expect(args.textContent).toContain("内容预览");
  });

  it("回执返回 false（已超时/已回答）→ 卡片留显过期提示", async () => {
    replyMock.mockResolvedValue(false);
    render(<InlineApprovalBar />);
    act(() => emit?.(request()));
    fireEvent.click(await screen.findByText("允许本次"));
    expect(await screen.findByText(/这次请求已经过期/)).toBeTruthy();
    expect(screen.queryByText("允许本次")).toBeNull();
    fireEvent.click(screen.getByText("知道了"));
    await waitFor(() => expect(screen.queryByTestId("approval-card")).toBeNull());
  });

  it("plan_confirm → 确认卡三按钮；按此执行切 Do 并放行", async () => {
    render(<InlineApprovalBar />);
    act(() =>
      emit?.(
        request({
          tool: "plan_confirm",
          remote: false,
          argsSummary:
            "确认执行计划\n目标：整理笔记\n步数：2\n1. 读取原笔记\n2. 写入 workspace",
        }),
      ),
    );
    const card = await screen.findByTestId("plan-confirm-card");
    expect(card.textContent).toContain("整理笔记");
    expect(card.textContent).toContain("读取原笔记");
    expect(card.textContent).toContain("写入 workspace");
    expect(screen.queryByText("允许本次")).toBeNull();
    expect(screen.queryByText("本会话允许")).toBeNull();

    fireEvent.click(screen.getByRole("button", { name: "按此执行" }));
    await waitFor(() => expect(setRunModeMock).toHaveBeenCalledWith("s1", "do"));
    await waitFor(() => expect(replyMock).toHaveBeenCalledWith(7, true, "once"));
  });

  it("plan_confirm 先改计划 → 拒绝并预填 Composer", async () => {
    render(<InlineApprovalBar />);
    act(() =>
      emit?.(
        request({
          tool: "plan_confirm",
          argsSummary: "确认执行计划\n目标：周记\n步数：1\n1. 汇总记忆",
        }),
      ),
    );
    fireEvent.click(await screen.findByRole("button", { name: "先改计划" }));
    await waitFor(() => expect(replyMock).toHaveBeenCalledWith(7, false, "once"));
    expect(prefillMock).toHaveBeenCalledWith("先改一下计划「周记」：");
  });

  it("plan_confirm 取消 → 拒绝", async () => {
    render(<InlineApprovalBar />);
    act(() =>
      emit?.(
        request({
          tool: "plan_confirm",
          argsSummary: "确认执行计划\n目标：x\n步数：1\n1. y",
        }),
      ),
    );
    fireEvent.click(await screen.findByRole("button", { name: "取消" }));
    await waitFor(() => expect(replyMock).toHaveBeenCalledWith(7, false, "once"));
  });
});
