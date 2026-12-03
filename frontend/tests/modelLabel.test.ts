import { describe, expect, it } from "vitest";
import { modelIndexStatus, modelShortLabel } from "@/lib/modelLabel";

describe("modelLabel", () => {
  it("未加载时短名提示连接中", () => {
    expect(modelShortLabel(false, "ollama", "", "", [])).toBe("连接中…");
  });

  it("本地模型缩短过长 tag", () => {
    expect(
      modelShortLabel(true, "ollama", "qwen2.5-coder-longname", "ollama:x", [])
    ).toBe("qwen2.5-code…");
  });

  it("云端取条目名", () => {
    expect(
      modelShortLabel(true, "cloud", "", "cloud:a1", [
        { id: "a1", name: "DeepSeek" },
      ])
    ).toBe("DeepSeek");
  });

  it("索引状态带来源前缀", () => {
    expect(
      modelIndexStatus(true, "ollama", "qwen", "ollama:qwen", [])
    ).toBe("本地 · qwen");
    expect(
      modelIndexStatus(true, "cloud", "", "cloud:a1", [
        { id: "a1", name: "DeepSeek" },
      ])
    ).toBe("云端 · DeepSeek");
  });
});
