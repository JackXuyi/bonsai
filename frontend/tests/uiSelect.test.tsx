import { describe, expect, it, vi } from "vitest";
import { fireEvent, render, screen } from "@testing-library/react";
import { Select } from "@/components/ui/Select";

describe("Select", () => {
  it("renders options and fires onChange", () => {
    const onChange = vi.fn();
    render(
      <Select
        aria-label="按结果筛选"
        options={[
          { value: "all", label: "全部" },
          { value: "ok", label: "成功" },
        ]}
        value="all"
        onChange={onChange}
      />
    );
    const el = screen.getByLabelText("按结果筛选") as HTMLSelectElement;
    expect(el.value).toBe("all");
    fireEvent.change(el, { target: { value: "ok" } });
    expect(onChange).toHaveBeenCalled();
  });
});
