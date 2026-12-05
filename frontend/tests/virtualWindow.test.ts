import { describe, expect, it } from "vitest";
import {
  computeVirtualWindow,
  MCP_VIRTUALIZE_THRESHOLD,
} from "@/lib/virtualWindow";

describe("computeVirtualWindow", () => {
  it("does not virtualize below threshold", () => {
    const w = computeVirtualWindow(10, 0, 400, 40);
    expect(w.virtualized).toBe(false);
    expect(w.start).toBe(0);
    expect(w.end).toBe(10);
  });

  it("windows 60 rows to a small slice", () => {
    expect(MCP_VIRTUALIZE_THRESHOLD).toBe(40);
    const w = computeVirtualWindow(60, 0, 200, 40, 4, 40);
    expect(w.virtualized).toBe(true);
    expect(w.end - w.start).toBeLessThan(60);
    expect(w.end - w.start).toBeLessThanOrEqual(Math.ceil(200 / 40) + 8);
    expect(w.spacerBottom).toBeGreaterThan(0);
  });

  it("advances start when scrolled", () => {
    const w = computeVirtualWindow(80, 400, 200, 40, 2, 40);
    expect(w.start).toBeGreaterThan(0);
    expect(w.spacerTop).toBe(w.start * 40);
  });
});
