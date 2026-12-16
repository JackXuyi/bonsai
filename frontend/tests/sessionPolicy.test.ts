import { describe, expect, it } from "vitest";
import {
  normalizeRunMode,
  runModeChoices,
} from "@/lib/sessionPolicy";

describe("sessionPolicy run mode", () => {
  it("normalizeRunMode defaults unknown to do", () => {
    expect(normalizeRunMode(undefined)).toBe("do");
    expect(normalizeRunMode(null)).toBe("do");
    expect(normalizeRunMode("weird")).toBe("do");
    expect(normalizeRunMode("ask")).toBe("ask");
    expect(normalizeRunMode("plan")).toBe("plan");
    expect(normalizeRunMode("do")).toBe("do");
  });

  it("runModeChoices exposes ask/plan/do", () => {
    expect(runModeChoices().map((c) => c.id)).toEqual(["ask", "plan", "do"]);
  });

  it("做 mode hint mentions calendar approval", () => {
    const doChoice = runModeChoices().find((c) => c.id === "do");
    expect(doChoice?.hint).toMatch(/日历|批准/);
  });
});
