import { describe, expect, it } from "vitest";
import { fireEvent, render, screen } from "@testing-library/react";
import {
  StanceMark,
  stanceKindFromFilter,
} from "@/components/chat/StanceMark";

describe("stanceKindFromFilter", () => {
  it("优先 explicit，其次 hedged，再次 affirmation", () => {
    expect(
      stanceKindFromFilter({
        explicit_disagreement: true,
        hedged_disagreement: true,
        unconditional_affirmation: true,
      })
    ).toBe("explicit");
    expect(
      stanceKindFromFilter({
        hedged_disagreement: true,
        unconditional_affirmation: true,
      })
    ).toBe("hedged");
    expect(
      stanceKindFromFilter({ unconditional_affirmation: true })
    ).toBe("affirmation");
    expect(stanceKindFromFilter({})).toBeNull();
  });
});

describe("StanceMark", () => {
  it("渲染「它不同意」并可展开说明", () => {
    render(
      <StanceMark filter={{ explicit_disagreement: true }} />
    );
    const btn = screen.getByRole("button", { name: "它不同意" });
    expect(btn).toBeTruthy();
    fireEvent.click(btn);
    expect(
      screen.getByText("这一轮它明确表达了不同看法。")
    ).toBeTruthy();
  });

  it("无 filter 时不渲染", () => {
    const { container } = render(<StanceMark filter={{}} />);
    expect(container.querySelector("[data-testid=stance-mark]")).toBeNull();
  });
});
