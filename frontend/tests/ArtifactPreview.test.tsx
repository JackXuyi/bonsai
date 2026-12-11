import { beforeEach, describe, expect, it, vi } from "vitest";
import { fireEvent, render, screen, waitFor, within } from "@testing-library/react";
import { ArtifactPreview } from "@/components/chat/ArtifactPreview";
import { ChatPane } from "@/components/chat/ChatPane";
import { SessionArtifacts } from "@/components/chat/SessionArtifacts";
import { useChatStore } from "@/lib/stores/chatStore";
import { DEFAULT_SESSION_ID, useSessionStore } from "@/lib/stores/sessionStore";
import { useUiStore } from "@/lib/stores/uiStore";
import type { ArtifactPreview as Preview } from "@/lib/types";

const h = vi.hoisted(() => ({ tauri: true, wide: true }));

vi.mock("next/navigation", () => ({
  useRouter: () => ({ push: vi.fn(), back: vi.fn() }),
}));

vi.mock("next/link", () => ({
  default: ({
    href,
    children,
    ...rest
  }: {
    href: string;
    children: React.ReactNode;
  }) => (
    <a href={href} {...rest}>
      {children}
    </a>
  ),
}));

vi.mock("@tauri-apps/api/core", () => ({
  convertFileSrc: (path: string) => `asset://localhost/${path}`,
  invoke: vi.fn().mockResolvedValue(null),
}));

vi.mock("@/lib/tauriInvoke", () => ({
  get inTauri() {
    return h.tauri;
  },
  invokeWithTimeout: vi.fn().mockRejectedValue(new Error("ipc not under test")),
}));

const listTask = vi.fn();
const listSession = vi.fn();
const preview = vi.fn();
const saveAs = vi.fn();
const history = vi.fn().mockResolvedValue([]);

vi.mock("@/lib/commands", async (importOriginal) => {
  const orig = await importOriginal<typeof import("@/lib/commands")>();
  return {
    ...orig,
    artifactListTask: (id: string) => listTask(id),
    artifactListSession: (id: string, limit?: number) => listSession(id, limit),
    artifactPreview: (path: string) => preview(path),
    artifactOpen: vi.fn().mockResolvedValue(undefined),
    artifactReveal: vi.fn().mockResolvedValue(undefined),
    artifactSaveAs: (path: string) => saveAs(path),
    dialogueHistory: (...args: unknown[]) => history(...args),
    dialogueChatStream: vi.fn().mockRejectedValue(new Error("not under test")),
  };
});

function setWide(wide: boolean) {
  h.wide = wide;
  Object.defineProperty(window, "matchMedia", {
    writable: true,
    configurable: true,
    value: (query: string) => ({
      matches: h.wide,
      media: query,
      onchange: null,
      addEventListener: () => {},
      removeEventListener: () => {},
      addListener: () => {},
      removeListener: () => {},
      dispatchEvent: () => false,
    }),
  });
}

function mdPreview(text: string): Preview {
  return {
    path: "/tmp/workspace/notes/a.md",
    name: "a.md",
    kind: "markdown",
    text,
    truncated: false,
    bytes: text.length,
  };
}

beforeEach(() => {
  h.tauri = true;
  setWide(true);
  localStorage.removeItem("bonsai.artifactPreviewWidth");
  listTask.mockReset().mockResolvedValue([
    {
      path: "notes/a.md",
      op: "write",
      task_id: "t1",
      session_id: "s1",
      created_at: "2026-12-05T12:00:00+08:00",
      bytes: 12,
    },
  ]);
  listSession.mockReset().mockResolvedValue([
    {
      path: "notes/from-drawer.md",
      op: "write",
      task_id: "t1",
      session_id: "s1",
      created_at: "2026-12-05T12:00:00+08:00",
      bytes: 4,
    },
  ]);
  preview.mockReset().mockResolvedValue(mdPreview("看 **重点** 这一句"));
  saveAs.mockReset().mockResolvedValue({ path: "/tmp/saved.html" });
  history.mockReset().mockResolvedValue([]);
  useChatStore.setState({
    messages: [{ id: 1, kind: "artifacts", text: "", artifactTaskId: "t1" }],
  });
  useSessionStore.setState({ currentId: DEFAULT_SESSION_ID, list: [], loaded: true });
  useUiStore.setState({ artifactPreviewPath: null, artifactPreviewReload: 0 });
});

describe("ChatPane 产物预览", () => {
  it("点文件名在右侧渲染 Markdown，不露出星号", async () => {
    render(<ChatPane />);
    fireEvent.click(await screen.findByRole("button", { name: "a.md" }));
    const pane = await screen.findByTestId("artifact-preview");
    expect(pane.getAttribute("data-layout")).toBe("dock");
    expect(pane.querySelector("strong")?.textContent).toBe("重点");
    expect(pane.textContent).not.toContain("**");
    expect(document.querySelector(".messages")).toBeTruthy();
  });

  it("预览失败时错误可见，消息流仍在", async () => {
    preview.mockRejectedValue(new Error("artifact_outside:路径不在授权目录"));
    render(<ChatPane />);
    fireEvent.click(await screen.findByRole("button", { name: "a.md" }));
    const err = await screen.findByTestId("artifact-preview-error");
    expect(err.textContent).toContain("路径不在授权目录");
    expect(document.querySelector(".messages")).toBeTruthy();
  });

  it("窄窗是浮层，点遮罩关闭", async () => {
    setWide(false);
    render(<ChatPane />);
    fireEvent.click(await screen.findByRole("button", { name: "a.md" }));
    const pane = await screen.findByTestId("artifact-preview");
    expect(pane.getAttribute("data-layout")).toBe("overlay");
    fireEvent.click(screen.getByTestId("artifact-preview-scrim"));
    await waitFor(() => expect(screen.queryByTestId("artifact-preview")).toBeNull());
  });

  it("换会话后面板卸载", async () => {
    render(<ChatPane />);
    fireEvent.click(await screen.findByRole("button", { name: "a.md" }));
    await screen.findByTestId("artifact-preview");
    useSessionStore.getState().switchTo("sess-b");
    await waitFor(() => expect(screen.queryByTestId("artifact-preview")).toBeNull());
  });
});

describe("ArtifactPreview 正文", () => {
  it("不支持的类型不渲染正文，仍可打开", async () => {
    preview.mockResolvedValue({
      path: "/tmp/a.png",
      name: "a.png",
      kind: "unsupported",
      text: null,
      truncated: false,
      bytes: 8,
    });
    render(
      <ArtifactPreview path="notes/a.png" reload={1} layout="dock" onClose={() => {}} />
    );
    const pane = await screen.findByTestId("artifact-preview");
    expect(await within(pane).findByTestId("artifact-preview-unsupported")).toBeTruthy();
    expect(pane.querySelector("pre")).toBeNull();
    expect(pane.textContent).not.toContain("NOT-TEXT");
    expect(within(pane).getByRole("button", { name: "打开" })).toBeTruthy();
  });

  it("顶栏是图标操作，可全屏与拖宽", async () => {
    render(
      <ArtifactPreview path="notes/a.md" reload={1} layout="dock" onClose={() => {}} />
    );
    const pane = await screen.findByTestId("artifact-preview");
    expect(within(pane).getByRole("button", { name: "打开" }).querySelector("svg")).toBeTruthy();
    expect(within(pane).getByRole("button", { name: "访达显示" })).toBeTruthy();
    expect(within(pane).getByRole("button", { name: "再改一版" })).toBeTruthy();
    expect(within(pane).getByRole("button", { name: "关闭" })).toBeTruthy();
    expect(within(pane).getByTestId("artifact-preview-resizer")).toBeTruthy();

    fireEvent.click(within(pane).getByRole("button", { name: "全屏" }));
    expect(pane.getAttribute("data-expanded")).toBe("true");
    expect(pane.className).toContain("fixed");
    expect(pane.className).toContain("inset-0");
    expect(pane.className.split(/\s+/)).not.toContain("relative");
    expect(within(pane).queryByTestId("artifact-preview-resizer")).toBeNull();
    expect(within(pane).getByRole("button", { name: "退出全屏" })).toBeTruthy();

    fireEvent.click(within(pane).getByRole("button", { name: "退出全屏" }));
    expect(pane.getAttribute("data-expanded")).toBe("false");
    expect(within(pane).getByTestId("artifact-preview-resizer")).toBeTruthy();
  });

  it("拖拽左边可改变宽度并写入 localStorage", async () => {
    render(
      <ArtifactPreview path="notes/a.md" reload={1} layout="dock" onClose={() => {}} />
    );
    const pane = await screen.findByTestId("artifact-preview");
    const handle = within(pane).getByTestId("artifact-preview-resizer");
    fireEvent.mouseDown(handle, { clientX: 500 });
    window.dispatchEvent(new MouseEvent("mousemove", { clientX: 420 }));
    window.dispatchEvent(new MouseEvent("mouseup", { clientX: 420 }));
    await waitFor(() => {
      expect(pane.style.width).toBe("460px");
      expect(localStorage.getItem("bonsai.artifactPreviewWidth")).toBe("460");
    });
  });

  it("html 走沙箱 iframe，不执行脚本", async () => {
    preview.mockResolvedValue({
      path: "/tmp/a.html",
      name: "a.html",
      kind: "html",
      text: "<script>alert(1)</script><p>hi</p>",
      truncated: false,
      bytes: 34,
    });
    render(
      <ArtifactPreview path="notes/a.html" reload={1} layout="dock" onClose={() => {}} />
    );
    const pane = await screen.findByTestId("artifact-preview");
    const htmlPane = await within(pane).findByTestId("html-preview-pane");
    expect(htmlPane.getAttribute("data-variant")).toBe("pane");
    // 产物栏不套 DiagramFrame 卡片壳
    expect(within(pane).queryByTestId("diagram-frame")).toBeNull();
    const frame = await within(pane).findByTestId("html-preview-frame");
    expect(frame.getAttribute("sandbox")).toBe("");
    expect(frame.getAttribute("srcdoc") || "").toContain("Content-Security-Policy");
    expect(frame.className).toMatch(/h-full|inset-0/);
    expect(pane.querySelector("script")).toBeNull();
    // 产物预览头提供下载；围栏工具条不重复。源码 / 复制收进顶栏图标。
    expect(within(pane).queryByTestId("html-preview-download")).toBeNull();
    expect(within(pane).getByRole("button", { name: "源码" }).getAttribute("title")).toBe(
      "源码"
    );
    expect(within(pane).getByRole("button", { name: "复制" }).getAttribute("title")).toBe(
      "复制"
    );
    expect(htmlPane.textContent).not.toContain("源码");
    fireEvent.click(within(pane).getByRole("button", { name: "下载" }));
    await waitFor(() => expect(saveAs).toHaveBeenCalledWith("notes/a.html"));

    fireEvent.click(within(pane).getByTestId("html-pane-toggle-source"));
    expect(within(pane).getByTestId("html-pane-source").textContent).toContain(
      "<p>hi</p>"
    );
    fireEvent.click(within(pane).getByTestId("html-pane-toggle-source"));
    expect(within(pane).getByTestId("html-preview-frame")).toBeTruthy();
  });

  it("image kind 显示 data_url", async () => {
    preview.mockResolvedValue({
      path: "/tmp/a.png",
      name: "a.png",
      kind: "image",
      text: null,
      truncated: false,
      bytes: 68,
      data_url:
        "data:image/png;base64,iVBORw0KGgoAAAANSUhEUgAAAAEAAAABCAYAAAAfFcSJAAAADUlEQVR42mP8z8BQDwAEhQGAhKmMIQAAAABJRU5ErkJggg==",
    });
    render(
      <ArtifactPreview path="notes/a.png" reload={1} layout="dock" onClose={() => {}} />
    );
    const pane = await screen.findByTestId("artifact-preview");
    expect(await within(pane).findByTestId("artifact-preview-image")).toBeTruthy();
  });

  it("同一路径 reload 变化会重读", async () => {
    const { rerender } = render(
      <ArtifactPreview path="notes/a.md" reload={1} layout="dock" onClose={() => {}} />
    );
    expect((await screen.findByTestId("artifact-preview")).textContent).toContain("重点");
    preview.mockResolvedValue(mdPreview("第二版正文"));
    rerender(
      <ArtifactPreview path="notes/a.md" reload={2} layout="dock" onClose={() => {}} />
    );
    await waitFor(() =>
      expect(screen.getByTestId("artifact-preview").textContent).toContain("第二版正文")
    );
    expect(preview).toHaveBeenCalledTimes(2);
  });
});

describe("SessionArtifacts", () => {
  it("点文件名打开同一预览路径", async () => {
    render(<SessionArtifacts sessionId="s1" active />);
    fireEvent.click(await screen.findByRole("button", { name: "from-drawer.md" }));
    expect(useUiStore.getState().artifactPreviewPath).toBe("notes/from-drawer.md");
  });
});
