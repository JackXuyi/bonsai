import { describe, expect, it, vi } from "vitest";
import { fireEvent, render, screen } from "@testing-library/react";

vi.mock("@/components/chat/EmptyStateFace", () => ({
  EmptyStateFace: () => <div data-testid="empty-state-face" />,
}));

vi.mock("@/lib/stores/llmStore", () => ({
  useLlmStore: (sel: (s: { cloudEntries: unknown[] }) => unknown) =>
    sel({ cloudEntries: [] }),
}));

import { ChatEmpty } from "@/components/chat/ChatEmpty";

describe("ChatEmpty", () => {
  it("说明空态，并让三条开场可以直接发送", () => {
    const onStart = vi.fn();
    render(<ChatEmpty onStart={onStart} />);

    expect(screen.getByTestId("empty-state-face")).toBeTruthy();
    expect(screen.getByText("还没聊过")).toBeTruthy();
    expect(screen.getByText("从一句小事开始就好。")).toBeTruthy();
    expect(screen.getByTestId("empty-do-tip").textContent).toMatch(/云端/);

    fireEvent.click(screen.getByRole("button", { name: "在忙什么？" }));
    expect(onStart).toHaveBeenCalledWith("在忙什么？");
    expect(screen.getByRole("button", { name: "帮我记一下今天的事" })).toBeTruthy();
    expect(screen.getByRole("button", { name: "帮我理一理手头的事" })).toBeTruthy();
  });
});
