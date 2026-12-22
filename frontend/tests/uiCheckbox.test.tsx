import { describe, expect, it, vi } from "vitest";
import { fireEvent, render, screen } from "@testing-library/react";
import { Checkbox } from "@/components/ui/Checkbox";

describe("Checkbox", () => {
  it("点击切换并回调 onCheckedChange", () => {
    const onCheckedChange = vi.fn();
    render(
      <Checkbox
        checked={false}
        onCheckedChange={onCheckedChange}
        label="仅远程"
      />
    );
    const box = screen.getByRole("checkbox", { name: "仅远程" });
    expect(box).toHaveProperty("checked", false);
    fireEvent.click(box);
    expect(onCheckedChange).toHaveBeenCalledWith(true);
  });

  it("disabled 时不触发回调", () => {
    const onCheckedChange = vi.fn();
    render(
      <Checkbox
        checked={false}
        disabled
        onCheckedChange={onCheckedChange}
        aria-label="选择 followup"
      />
    );
    fireEvent.click(screen.getByRole("checkbox", { name: "选择 followup" }));
    expect(onCheckedChange).not.toHaveBeenCalled();
  });

  it("受控 checked 反映到原生勾选", () => {
    const { rerender } = render(
      <Checkbox checked={false} onCheckedChange={() => undefined} label="选中" />
    );
    expect(screen.getByRole("checkbox", { name: "选中" })).toHaveProperty(
      "checked",
      false
    );
    rerender(
      <Checkbox checked onCheckedChange={() => undefined} label="选中" />
    );
    expect(screen.getByRole("checkbox", { name: "选中" })).toHaveProperty(
      "checked",
      true
    );
  });
});
