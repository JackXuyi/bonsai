import { describe, expect, it, vi } from "vitest";
import { fireEvent, render, screen } from "@testing-library/react";
import { ArtifactPanel } from "@/components/chat/ArtifactPanel";

describe("ArtifactPanel", () => {
  it("宽窗列出当前会话产物，关闭按钮收回面板", () => {
    const onClose = vi.fn();
    render(<ArtifactPanel sessionId="s1" wide onClose={onClose} />);

    const panel = screen.getByTestId("artifact-panel");
    expect(panel.getAttribute("data-layout")).toBe("dock");
    expect(panel.getAttribute("aria-label")).toBe("本会话产物");
    expect(screen.getByText("本会话还没有写入的文件。")).toBeTruthy();

    fireEvent.click(screen.getByRole("button", { name: "关闭产物" }));
    expect(onClose).toHaveBeenCalledOnce();
  });
});
