import { describe, expect, it, vi } from "vitest";
import { fireEvent, render, screen } from "@testing-library/react";
import { ComposerMoreMenu } from "@/components/chat/ComposerMoreMenu";

describe("ComposerMoreMenu", () => {
  it("关闭时不渲染；打开后可切模式并点技能/工具", () => {
    const onSetRunMode = vi.fn();
    const onSkill = vi.fn();
    const onTools = vi.fn();
    const { rerender } = render(
      <ComposerMoreMenu
        open={false}
        runMode="ask"
        chatBusy={false}
        slashOpen={false}
        toolsOpen={false}
        onSetRunMode={onSetRunMode}
        onSkill={onSkill}
        onTools={onTools}
      />
    );
    expect(screen.queryByRole("menu")).toBeNull();

    rerender(
      <ComposerMoreMenu
        open
        runMode="ask"
        chatBusy={false}
        slashOpen={false}
        toolsOpen={false}
        onSetRunMode={onSetRunMode}
        onSkill={onSkill}
        onTools={onTools}
      />
    );
    expect(screen.getByRole("menu", { name: "更多输入选项" })).toBeTruthy();
    fireEvent.click(screen.getByRole("radio", { name: "想" }));
    expect(onSetRunMode).toHaveBeenCalledWith("plan");
    fireEvent.click(screen.getByRole("menuitem", { name: "选择技能" }));
    expect(onSkill).toHaveBeenCalledTimes(1);
    fireEvent.click(screen.getByTestId("composer-mcp-tools"));
    expect(onTools).toHaveBeenCalledTimes(1);
  });
});
