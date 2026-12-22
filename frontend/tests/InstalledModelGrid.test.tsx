import { describe, expect, it, vi } from "vitest";
import { render, screen } from "@testing-library/react";
import { InstalledModelGrid } from "@/components/settings/InstalledModelGrid";

vi.mock("@/components/settings/ModelCard", () => ({
  ModelCard: ({ row }: { row: { name: string } }) => (
    <div data-testid={`model-${row.name}`}>{row.name}</div>
  ),
}));

describe("InstalledModelGrid", () => {
  it("无已装模型时展示紧凑空态", () => {
    render(
      <InstalledModelGrid
        installed={[]}
        catalog={[]}
        activeName=""
        testingId={null}
        fallback={false}
        onPick={vi.fn()}
        onRemove={vi.fn()}
      />
    );
    expect(screen.getByTestId("installed-models-empty")).toBeTruthy();
    expect(screen.getByText(/还没有已装模型/)).toBeTruthy();
  });

  it("有已装模型时渲染网格", () => {
    render(
      <InstalledModelGrid
        installed={[
          { name: "qwen", sizeBytes: 1, modified: "" },
        ]}
        catalog={[]}
        activeName="qwen"
        testingId={null}
        fallback={false}
        onPick={vi.fn()}
        onRemove={vi.fn()}
      />
    );
    const grid = screen.getByTestId("installed-models-grid");
    expect(grid.className).toContain("grid");
    expect(screen.getByTestId("model-qwen")).toBeTruthy();
  });
});
