import { describe, expect, it, vi } from "vitest";
import { fireEvent, render, screen } from "@testing-library/react";
import { IconButton } from "@/components/ui/IconButton";

describe("IconButton", () => {
  it("用 label 作为 aria-label 与 title，图标对读屏隐藏", () => {
    render(<IconButton label="刷新" icon="refresh" />);
    const btn = screen.getByRole("button", { name: "刷新" });
    expect(btn.getAttribute("aria-label")).toBe("刷新");
    expect(btn.getAttribute("title")).toBe("刷新");
    const svg = btn.querySelector("svg");
    expect(svg).toBeTruthy();
    expect(svg?.getAttribute("aria-hidden")).toBe("true");
    expect(btn.textContent).toBe("");
  });

  it("点击把事件交给调用方", () => {
    const onClick = vi.fn();
    render(<IconButton label="测试" icon="flask" size="xs" onClick={onClick} />);
    fireEvent.click(screen.getByRole("button", { name: "测试" }));
    expect(onClick).toHaveBeenCalledTimes(1);
  });

  it("loading 时禁用、暴露 busy，并收起图标", () => {
    render(<IconButton label="扫描本机" icon="scan" loading />);
    const btn = screen.getByRole("button", { name: "扫描本机" });
    expect(btn).toHaveProperty("disabled", true);
    expect(btn.getAttribute("aria-busy")).toBe("true");
    expect(btn.querySelector("svg")).toBeNull();
  });

  it("xs 尺寸对齐卡片行高", () => {
    render(<IconButton label="编辑" icon="edit" size="xs" />);
    const btn = screen.getByRole("button", { name: "编辑" });
    expect(btn.className).toMatch(/\bh-6\b/);
    expect(btn.className).toMatch(/\bw-6\b/);
  });

  it("允许用更具体的 title 覆盖默认提示", () => {
    render(
      <IconButton
        label="登录"
        icon="key"
        title="系统浏览器登录（PKCE）"
      />
    );
    const btn = screen.getByRole("button", { name: "登录" });
    expect(btn.getAttribute("title")).toBe("系统浏览器登录（PKCE）");
  });
});
