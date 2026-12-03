import { describe, expect, it } from "vitest";
import { parsePlanConfirmSummary } from "@/lib/planConfirm";

describe("parsePlanConfirmSummary", () => {
  it("解析目标与编号步骤", () => {
    const p = parsePlanConfirmSummary(
      "确认执行计划\n目标：整理下载\n步数：2\n1. 列出文件\n2. 写入清单",
    );
    expect(p.goal).toBe("整理下载");
    expect(p.stepCount).toBe(2);
    expect(p.steps).toEqual(["列出文件", "写入清单"]);
  });

  it("缺字段时兜底", () => {
    const p = parsePlanConfirmSummary("");
    expect(p.goal).toBe("（未命名计划）");
    expect(p.steps).toEqual([]);
    expect(p.stepCount).toBe(0);
  });
});
