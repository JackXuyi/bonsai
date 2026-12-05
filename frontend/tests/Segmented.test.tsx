import { describe, expect, it, vi } from "vitest";
import { fireEvent, render, screen } from "@testing-library/react";
import { Segmented } from "@/components/ui/Segmented";

describe("Segmented", () => {
  it("选中项 aria-checked，点击切换", () => {
    const onChange = vi.fn();
    render(
      <Segmented
        aria-label="频率"
        value="default"
        onChange={onChange}
        options={[
          { value: "low", label: "少", testId: "seg-low" },
          { value: "default", label: "默认", testId: "seg-default" },
          { value: "high", label: "多", testId: "seg-high" },
        ]}
      />
    );
    expect(screen.getByTestId("seg-default").getAttribute("aria-checked")).toBe(
      "true"
    );
    fireEvent.click(screen.getByTestId("seg-high"));
    expect(onChange).toHaveBeenCalledWith("high");
  });

  it("disabled 时不触发 onChange", () => {
    const onChange = vi.fn();
    render(
      <Segmented
        disabled
        value="a"
        onChange={onChange}
        options={[
          { value: "a", label: "A" },
          { value: "b", label: "B", testId: "seg-b" },
        ]}
      />
    );
    fireEvent.click(screen.getByTestId("seg-b"));
    expect(onChange).not.toHaveBeenCalled();
  });
});
