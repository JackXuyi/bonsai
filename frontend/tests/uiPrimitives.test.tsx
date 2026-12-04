import { describe, expect, it, vi } from "vitest";
import { fireEvent, render, screen } from "@testing-library/react";
import { Button } from "@/components/ui/Button";
import { CardHead } from "@/components/ui/CardHead";
import { StatePanel } from "@/components/ui/StatePanel";
import { Toggle } from "@/components/ui/Toggle";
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

  it("CardHead 渲染标题副文案与操作槽", () => {
    render(
      <CardHead title="文件" sub="可写工作区" action={<button type="button">开</button>} />
    );
    expect(screen.getByText("文件")).toBeTruthy();
    expect(screen.getByText("可写工作区")).toBeTruthy();
    expect(screen.getByRole("button", { name: "开" })).toBeTruthy();
  });

  it("Toggle master 切换时回调", () => {
    const onCheckedChange = vi.fn();
    render(
      <Toggle
        variant="master"
        label="总开关"
        srLabel="开启测试"
        checked={false}
        onCheckedChange={onCheckedChange}
      />
    );
    fireEvent.click(screen.getByRole("checkbox"));
    expect(onCheckedChange).toHaveBeenCalledWith(true);
  });
});
