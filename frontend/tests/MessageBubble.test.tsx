import { describe, expect, it, vi } from "vitest";
import { fireEvent, render } from "@testing-library/react";
import { MessageBubble } from "@/components/chat/MessageBubble";
import type { ChatMessage } from "@/lib/stores/chatStore";

// 气泡内嵌操作条（spec-s8）用到 next/navigation 的 useRouter
vi.mock("next/navigation", () => ({
  useRouter: () => ({ push: vi.fn(), back: vi.fn() }),
}));

vi.mock("@/components/chat/ArtifactBar", () => ({
  ArtifactBar: ({ taskId }: { taskId: string }) => (
    <div data-testid="artifact-bar">{taskId}</div>
  ),
}));

describe("MessageBubble", () => {
  it("user / bot 形态与 proactive 变体", () => {
    const user: ChatMessage = { id: 1, kind: "user", text: "在忙什么？" };
    const { container, rerender } = render(<MessageBubble message={user} />);
    expect(container.querySelector(".bubble.user")).toBeTruthy();
    expect(container.querySelector(".bubble.user")?.textContent).toContain("在忙什么？");

    const bot: ChatMessage = {
      id: 2,
      kind: "bot",
      text: "在看你写代码",
      proactive: true,
      note: "它自己开口的",
    };
    rerender(<MessageBubble message={bot} />);
    const el = container.querySelector(".bubble.bot")!;
    expect(el.className).toContain("proactive");
    expect(el.querySelector(".badge")?.textContent).toBe("它自己开口的");
  });

  it("流式 streaming 渲染 caret；typing 渲染三点", () => {
    const streaming: ChatMessage = { id: 3, kind: "bot", text: "想", streaming: true };
    const { container, rerender } = render(<MessageBubble message={streaming} />);
    expect(container.querySelector(".caret")).toBeTruthy();

    const typing: ChatMessage = { id: 4, kind: "typing", text: "" };
    rerender(<MessageBubble message={typing} />);
    const typingEl = container.querySelector(".bubble.typing");
    expect(typingEl?.getAttribute("aria-label")).toBe("正在想");
    expect(typingEl?.querySelectorAll("i")).toHaveLength(3);
    expect(typingEl?.textContent).toContain("正在想");
  });

  it("失败行展示 hint；retryable 才出重试按钮", () => {
    const onRetry = vi.fn();
    const failed: ChatMessage = {
      id: 10,
      kind: "bot",
      text: "API Key 或额度不对，去设置里看一下",
      failure: { kind: "auth", message: "API Key 或额度不对，去设置里看一下", retryable: false },
    };
    const { container, rerender } = render(
      <MessageBubble message={failed} onRetry={onRetry} />
    );
    expect(container.querySelector(".turn-failure-text")?.textContent).toContain("API Key");
    expect(container.querySelector(".turn-failure-retry")).toBeNull();

    const retryable: ChatMessage = {
      id: 11,
      kind: "bot",
      text: "云端出故障了（不是你的问题）",
      failure: {
        kind: "server",
        message: "云端出故障了（不是你的问题）",
        retryable: true,
      },
    };
    rerender(<MessageBubble message={retryable} onRetry={onRetry} />);
    const btn = container.querySelector(".turn-failure-retry") as HTMLButtonElement;
    expect(btn).toBeTruthy();
    btn.click();
    expect(onRetry).toHaveBeenCalledWith(11);
  });

  it("artifacts 气泡渲染产物条入口", () => {
    const msg: ChatMessage = {
      id: 20,
      kind: "artifacts",
      text: "",
      artifactTaskId: "task-xyz",
    };
    const { container } = render(<MessageBubble message={msg} />);
    expect(container.querySelector("[data-testid=artifact-bar]")).toBeTruthy();
  });

  it("bot 消息按 markdown 渲染，user 消息保持原文", () => {
    const bot: ChatMessage = {
      id: 5,
      kind: "bot",
      text: "**重点**：两件事\n\n- 第一条\n- 第二条",
    };
    const { container, unmount } = render(<MessageBubble message={bot} />);
    const md = container.querySelector(".bubble.bot .md")!;
    expect(md).toBeTruthy();
    expect(md.querySelector("strong")?.textContent).toBe("重点");
    expect(md.querySelectorAll("li")).toHaveLength(2);
    // 原始星号不应再露出
    expect(md.textContent).not.toContain("**");
    unmount();

    const user: ChatMessage = { id: 6, kind: "user", text: "**照原样显示**" };
    const userView = render(<MessageBubble message={user} />);
    const body = userView.container.querySelector(".bubble.user .body")!;
    expect(body.textContent).toBe("**照原样显示**");
    expect(userView.container.querySelector(".bubble.user .md")).toBeNull();
  });

  it("用户消息可进入行内编辑并提交", () => {
    const onEditResend = vi.fn();
    const user: ChatMessage = { id: 7, kind: "user", text: "原话" };
    const { container, getByRole, getByText, getByLabelText } = render(
      <MessageBubble message={user} onEditResend={onEditResend} />
    );
    fireEvent.click(getByRole("button", { name: "编辑" }));
    const area = getByLabelText("编辑消息") as HTMLTextAreaElement;
    expect(area.value).toBe("原话");
    fireEvent.change(area, { target: { value: "改过的话" } });
    fireEvent.click(getByText("发送"));
    expect(onEditResend).toHaveBeenCalledWith(7, "改过的话");
    // 提交后退出编辑态
    expect(container.querySelector("textarea")).toBeNull();
  });

  it("回合进行中不展示编辑入口", () => {
    const user: ChatMessage = { id: 8, kind: "user", text: "忙着" };
    const { queryByRole } = render(
      <MessageBubble message={user} onEditResend={vi.fn()} chatBusy />
    );
    expect(queryByRole("button", { name: "编辑" })).toBeNull();
  });

  it("结构化展示块挂在正文下方；流式中不渲染", () => {
    const msg: ChatMessage = {
      id: 30,
      kind: "bot",
      text: "搜到了两条。",
      blocks: [
        {
          kind: "web_hits",
          query: "bonsai",
          hits: [
            {
              title: "Bonsai",
              url: "https://example.com/bonsai",
              snippet: "一个桌面伙伴",
            },
          ],
        },
      ],
    };
    const { container, rerender } = render(<MessageBubble message={msg} />);
    const md = container.querySelector(".bubble.bot .md")!;
    const cards = container.querySelector("[data-testid=display-blocks]")!;
    expect(cards).toBeTruthy();
    expect(md.compareDocumentPosition(cards) & Node.DOCUMENT_POSITION_FOLLOWING).toBeTruthy();
    expect(container.textContent).toContain("Bonsai");

    rerender(<MessageBubble message={{ ...msg, streaming: true }} />);
    expect(container.querySelector("[data-testid=display-blocks]")).toBeNull();
  });
});
