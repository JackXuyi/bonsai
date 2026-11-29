import { describe, expect, it, vi } from "vitest";
import { fireEvent, render, screen } from "@testing-library/react";
import { Button } from "@/components/ui/Button";
import { StatePanel } from "@/components/ui/StatePanel";
import { cn } from "@/lib/cn";

describe("ui primitives", () => {
  it("cn 过滤假值", () => {
    expect(cn("a", false, null, undefined, "b")).toBe("a b");
  });

  it("Button loading 时禁用并暴露 busy", () => {
    render(
      <Button loading variant="primary">
        保存
      </Button>
    );
    const btn = screen.getByRole("button", { name: "保存" });
    expect(btn).toHaveProperty("disabled", true);
    expect(btn.getAttribute("aria-busy")).toBe("true");
  });

  it("StatePanel error 可触发恢复动作", () => {
    const onAction = vi.fn();
    render(
      <StatePanel
        kind="error"
        title="读取失败"
        description="网络不通"
        actionLabel="重试"
        onAction={onAction}
      />
    );
    fireEvent.click(screen.getByRole("button", { name: "重试" }));
    expect(onAction).toHaveBeenCalledTimes(1);
    expect(screen.getByRole("alert")).toBeTruthy();
  });
});
