import { describe, expect, it } from "vitest";
import { groupByVendor, modelVendor } from "@/lib/modelVendor";

describe("modelVendor", () => {
  it("按 tag 前缀识别所属公司", () => {
    expect(modelVendor("qwen3.5:2b")).toBe("阿里");
    expect(modelVendor("gemma3:4b")).toBe("Google");
    expect(modelVendor("llama3.2:3b")).toBe("Meta");
    expect(modelVendor("deepseek-r1:8b")).toBe("DeepSeek");
    expect(modelVendor("custom:latest")).toBe("其他");
  });

  it("分组顺序固定，组内保持原顺序", () => {
    const groups = groupByVendor(
      ["deepseek-r1:1.5b", "llama3.2:3b", "qwen3:8b", "gemma3:1b", "qwen3.5:4b"],
      (tag) => tag,
    );
    expect(groups.map((g) => g.vendor)).toEqual(["阿里", "Google", "Meta", "DeepSeek"]);
    expect(groups[0].items).toEqual(["qwen3:8b", "qwen3.5:4b"]);
  });
});
