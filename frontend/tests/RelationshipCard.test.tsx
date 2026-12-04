import { beforeEach, describe, expect, it, vi } from "vitest";
import { render, screen, fireEvent, waitFor } from "@testing-library/react";

vi.hoisted(() => {
  Object.defineProperty(window, "__TAURI_INTERNALS__", {
    value: { invoke: () => Promise.resolve(null) },
    writable: true,
  });
});

import { RelationshipCard } from "@/components/tools/RelationshipCard";
import { useUiStore } from "@/lib/stores/uiStore";

const resetMock = vi.fn();
const drainMock = vi.fn();
const toastMock = vi.fn();

vi.mock("@/lib/commands", async (importOriginal) => {
  const orig = await importOriginal<typeof import("@/lib/commands")>();
  return { ...orig, relationshipReset: () => resetMock() };
});

vi.mock("@/lib/announcements", () => ({
  drainRelationshipAnnouncements: () => drainMock(),
}));

vi.mock("@/lib/stores/uiStore", async (importOriginal) => {
  const orig = await importOriginal<typeof import("@/lib/stores/uiStore")>();
  return { ...orig, toast: (msg: string) => toastMock(msg) };
});

beforeEach(() => {
  resetMock.mockReset().mockResolvedValue(undefined);
  drainMock.mockReset().mockResolvedValue(undefined);
  toastMock.mockReset();
  useUiStore.setState({
    relationship: {
      stage: 0,
      stage_name: "拘谨",
      day_index: 2,
      cold: false,
      paused: false,
      pending: [],
    },
    model3dOneShotAt: 0,
  });
});

describe("RelationshipCard", () => {
  it("旁白叙事，无进度条/分数", () => {
    render(<RelationshipCard />);
    const card = screen.getByTestId("relationship-card");
    expect(card.textContent).toContain("它对你的理解");
    expect(card.textContent).toContain("互相观察");
    expect(card.querySelector("progress")).toBeNull();
    expect(card.textContent).not.toMatch(/\d+\s*%/);
  });

  it("重新认识两步确认后 reset + 舞台微演脉冲", async () => {
    render(<RelationshipCard />);
    fireEvent.click(screen.getByRole("button", { name: "重新认识" }));
    expect(resetMock).not.toHaveBeenCalled();
    fireEvent.click(screen.getByRole("button", { name: "再点一次" }));
    await waitFor(() => expect(resetMock).toHaveBeenCalledTimes(1));
    expect(drainMock).toHaveBeenCalled();
    expect(toastMock).toHaveBeenCalled();
    expect(useUiStore.getState().model3dOneShotAt).toBe(1);
  });
});
