import { beforeEach, describe, expect, it, vi } from "vitest";
import { render, screen } from "@testing-library/react";

// inTauri 在模块加载时求值，必须先于导入定义 Tauri 运行时标记
vi.hoisted(() => {
  Object.defineProperty(window, "__TAURI_INTERNALS__", {
    value: { invoke: () => Promise.resolve(null) },
    writable: true,
  });
});

import { PersonaCard, MODE_LABEL } from "@/components/tools/PersonaCard";
import type { PersonaSnapshot } from "@/lib/types";

const snapMock = vi.fn();

vi.mock("@/lib/commands", async (importOriginal) => {
  const orig = await importOriginal<typeof import("@/lib/commands")>();
  return { ...orig, personaSnapshot: () => snapMock() };
});

// jsdom 没有 Tauri 运行时，事件监听 mock 成 no-op
vi.mock("@/lib/tauriListen", async (importOriginal) => {
  const orig = await importOriginal<typeof import("@/lib/tauriListen")>();
  return { ...orig, useTauriEvent: () => undefined };
});

function fixture(
  mode: PersonaSnapshot["relationshipMode"],
  overdue = false,
): PersonaSnapshot {
  return {
    card: {
      name: "大肥鱼",
      tone: "回复偏慢偏短，先想后说",
      constitutionItems: ["宁可说不知道，也不编", "不评价用户的外貌"],
      bannedForms: ["虽然很有道理，但"],
    },
    relationshipMode: mode,
    relationshipStage: 0,
    faceState: "calm",
    growthStage: 0,
    dormant: false,
    disagreementBudget: {
      turnsWithout: 2,
      perTurns: 5,
      overdue,
    },
  };
}

beforeEach(() => {
  snapMock.mockReset();
  snapMock.mockResolvedValue(fixture("rusty"));
});

describe("PersonaCard", () => {
  it("此刻置前 + 人话副题；rusty → 生疏", async () => {
    render(<PersonaCard />);
    expect(await screen.findByText("生疏")).toBeTruthy();
    const card = screen.getByTestId("persona-card");
    expect(card.textContent).toContain("此刻");
    expect(card.textContent).toContain("底子定了；换模型也还是它");
  });

  it("MODE_LABEL 全档位映射齐", () => {
    expect(MODE_LABEL.reserved).toBe("拘谨");
    expect(MODE_LABEL.familiar).toBe("熟络");
    expect(MODE_LABEL.direct).toBe("会顶嘴");
    expect(MODE_LABEL.rusty).toBe("生疏");
  });

  it("反对预算人话；数字只在 title", async () => {
    render(<PersonaCard />);
    const row = await screen.findByTestId("disagreement-budget");
    expect(row.textContent).toContain("还会顶你两句");
    expect(row.getAttribute("title")).toContain("2");
    expect(row.getAttribute("title")).toContain("5");
  });

  it("overdue 换句", async () => {
    snapMock.mockResolvedValue(fixture("direct", true));
    render(<PersonaCard />);
    const row = await screen.findByTestId("disagreement-budget");
    expect(row.textContent).toContain("这阵子太顺着你了");
  });

  it("规矩默认折叠", async () => {
    render(<PersonaCard />);
    const fold = await screen.findByTestId("persona-rules");
    expect(fold.tagName.toLowerCase()).toBe("details");
    expect((fold as HTMLDetailsElement).open).toBe(false);
    expect(fold.textContent).toContain("它守着的规矩");
    expect(fold.textContent).toContain("3 条");
  });
});
