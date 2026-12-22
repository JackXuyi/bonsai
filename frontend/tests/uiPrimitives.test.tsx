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

  it("Button variant 独占底色字色，避免与 base 互盖", () => {
    const { rerender } = render(<Button variant="primary">主</Button>);
    const primary = screen.getByRole("button", { name: "主" });
    expect(primary.className).toMatch(/\bbg-accent\b/);
    expect(primary.className).toMatch(/\btext-white\b/);
    expect(primary.className).not.toMatch(/\bbg-transparent\b/);
    expect(primary.className).not.toMatch(/\btext-ink\b/);

    rerender(<Button variant="secondary">次</Button>);
    const secondary = screen.getByRole("button", { name: "次" });
    expect(secondary.className).toMatch(/\bbg-card\b/);
    expect(secondary.className).toMatch(/\bborder-line\b/);
    expect(secondary.className).toMatch(/\btext-ink\b/);
    expect(secondary.className).not.toMatch(/\bbg-transparent\b/);
  });

  it("Button 默认不折行且不被 flex 压窄", () => {
    render(<Button variant="secondary">保存</Button>);
    const btn = screen.getByRole("button", { name: "保存" });
    expect(btn.className).toMatch(/\bwhitespace-nowrap\b/);
    expect(btn.className).toMatch(/\bshrink-0\b/);
  });

  it("Button auto 允许复合内容折行", () => {
    render(
      <Button size="auto" variant="secondary">
        皮肤说明
      </Button>
    );
    const btn = screen.getByRole("button", { name: "皮肤说明" });
    expect(btn.className).not.toMatch(/\bwhitespace-nowrap\b/);
    expect(btn.className).toMatch(/\bshrink-0\b/);
  });

  it("Button primary 禁用态用 accent-ink，避免白字低对比", () => {
    render(
      <Button variant="primary" disabled>
        保存
      </Button>
    );
    const btn = screen.getByRole("button", { name: "保存" });
    expect(btn.className).toMatch(/disabled:bg-accent-wash/);
    expect(btn.className).toMatch(/disabled:text-accent-ink/);
    expect(btn.className).not.toMatch(/disabled:opacity-/);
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
