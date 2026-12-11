import { beforeEach, describe, expect, it, vi } from "vitest";
import { fireEvent, render, screen, waitFor } from "@testing-library/react";

vi.hoisted(() => {
  Object.defineProperty(window, "__TAURI_INTERNALS__", {
    value: { invoke: () => Promise.resolve(null) },
    writable: true,
  });
});

import { ArtifactBar } from "@/components/chat/ArtifactBar";
import type { Artifact } from "@/lib/types";

const listMock = vi.fn();
const openMock = vi.fn();
const revealMock = vi.fn();
const saveAsMock = vi.fn();
const prefillMock = vi.fn();
const previewMock = vi.fn();
const bumpMock = vi.fn();
const toastMock = vi.fn();
let openPath: string | null = null;

vi.mock("@/lib/commands", async (importOriginal) => {
  const orig = await importOriginal<typeof import("@/lib/commands")>();
  return {
    ...orig,
    artifactListTask: (id: string) => listMock(id),
    artifactOpen: (path: string) => openMock(path),
    artifactReveal: (path: string) => revealMock(path),
    artifactSaveAs: (path: string) => saveAsMock(path),
  };
});

vi.mock("@/lib/stores/uiStore", () => ({
  toast: (...args: unknown[]) => toastMock(...args),
  useUiStore: Object.assign(
    (sel: (s: { setComposerPrefill: (t: string | null) => void }) => unknown) =>
      sel({ setComposerPrefill: prefillMock }),
    {
      getState: () => ({
        setComposerPrefill: prefillMock,
        setArtifactPreviewPath: previewMock,
        bumpArtifactPreview: bumpMock,
        artifactPreviewPath: openPath,
      }),
    }
  ),
}));

function art(over: Partial<Artifact> = {}): Artifact {
  return {
    path: "notes/a.md",
    op: "write",
    task_id: "t1",
    session_id: "s1",
    created_at: "2026-12-03T12:00:00+08:00",
    bytes: null,
    ...over,
  };
}

beforeEach(() => {
  openPath = null;
  for (const m of [
    listMock,
    openMock,
    revealMock,
    saveAsMock,
    prefillMock,
    previewMock,
    bumpMock,
    toastMock,
  ]) {
    m.mockReset();
  }
  listMock.mockResolvedValue([art()]);
  openMock.mockResolvedValue(undefined);
  revealMock.mockResolvedValue(undefined);
  saveAsMock.mockResolvedValue({ path: "/tmp/out.html" });
});

describe("ArtifactBar", () => {
  it("列出路径并支持打开 / 访达 / 再改一版", async () => {
    render(<ArtifactBar taskId="t1" />);
    await waitFor(() => expect(listMock).toHaveBeenCalledWith("t1"));
    const bar = await screen.findByTestId("artifact-bar");
    expect(bar.textContent).toContain("a.md");
    expect(bar.textContent).toContain("write");

    fireEvent.click(screen.getByRole("button", { name: "打开" }));
    await waitFor(() => expect(openMock).toHaveBeenCalledWith("notes/a.md"));

    fireEvent.click(screen.getByRole("button", { name: "访达显示" }));
    await waitFor(() => expect(revealMock).toHaveBeenCalledWith("notes/a.md"));

    fireEvent.click(screen.getByRole("button", { name: "再改一版" }));
    expect(prefillMock).toHaveBeenCalledWith("按这个再改一版：notes/a.md");

    fireEvent.click(screen.getByRole("button", { name: "a.md" }));
    expect(previewMock).toHaveBeenCalledWith("notes/a.md");

    expect(screen.queryByTestId("artifact-preview-btn")).toBeNull();
    expect(screen.queryByTestId("artifact-download-btn")).toBeNull();
  });

  it("html 产物显示预览与下载", async () => {
    listMock.mockResolvedValue([art({ path: "notes/card.html" })]);
    render(<ArtifactBar taskId="t1" />);
    await screen.findByTestId("artifact-bar");

    fireEvent.click(screen.getByTestId("artifact-preview-btn"));
    expect(previewMock).toHaveBeenCalledWith("notes/card.html");

    fireEvent.click(screen.getByTestId("artifact-download-btn"));
    await waitFor(() =>
      expect(saveAsMock).toHaveBeenCalledWith("notes/card.html")
    );
    await waitFor(() => expect(toastMock).toHaveBeenCalled());
  });

  it("预览已打开同一路径时，列表回来会要求刷新", async () => {
    openPath = "notes/a.md";
    render(<ArtifactBar taskId="t1" />);
    await waitFor(() => expect(bumpMock).toHaveBeenCalledWith("notes/a.md"));
  });

  it("列表失败时显示错误", async () => {
    listMock.mockRejectedValue(new Error("artifact_query:数据库忙"));
    render(<ArtifactBar taskId="t-err" />);
    const err = await screen.findByTestId("artifact-error");
    expect(err.textContent).toContain("数据库忙");
  });

  it("无产物时不渲染条", async () => {
    listMock.mockResolvedValue([]);
    const { container } = render(<ArtifactBar taskId="t-empty" />);
    await waitFor(() => expect(listMock).toHaveBeenCalled());
    await waitFor(() =>
      expect(container.querySelector("[data-testid=artifact-bar]")).toBeNull()
    );
  });
});
