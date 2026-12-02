import { render, screen } from "@testing-library/react";
import { describe, expect, it } from "vitest";
import { FactsPrefsList } from "@/components/memory/FactsPrefsList";

describe("FactsPrefsList copy (plan-memory-layers M3)", () => {
  it("区分偏好、边界，并把存量 boundary 偏好标成历史", () => {
    render(
      <FactsPrefsList
        facts={[]}
        preferences={[
          {
            id: 1,
            ts: "2026-12-02T00:00:00Z",
            category: "like",
            content: "喜欢雨天",
            confidence: 0.9,
          },
          {
            id: 2,
            ts: "2026-12-02T00:00:00Z",
            category: "boundary",
            content: "历史误写的边界偏好",
            confidence: 0.8,
          },
        ]}
        boundaries={[{ id: 1, content: "不准弹窗" }]}
      />,
    );

    expect(screen.getByText(/喜好\/习惯\/背景/)).toBeTruthy();
    expect(screen.getByText(/不准做的事/)).toBeTruthy();
    expect(screen.getByText(/边界（历史）/)).toBeTruthy();
    expect(screen.getByText(/喜欢 · 喜欢雨天/)).toBeTruthy();
  });
});
