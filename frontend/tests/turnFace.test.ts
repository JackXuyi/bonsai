import { describe, expect, it } from "vitest";
import { faceForMessage, settleTurnFace } from "@/lib/turnFace";
import type { ChatMessage } from "@/lib/stores/chatStore";

describe("settleTurnFace", () => {
  it("失败 / 取消映射稳定态", () => {
    expect(settleTurnFace({ failure: { kind: "canceled" } })).toBe("sleepy");
    expect(settleTurnFace({ failure: { kind: "timeout" } })).toBe("displeased");
  });

  it("立场与主动映射", () => {
    expect(settleTurnFace({ proactive: true })).toBe("greeted");
    expect(
      settleTurnFace({ filter: { explicit_disagreement: true } })
    ).toBe("focused");
    expect(
      settleTurnFace({ filter: { hedged_disagreement: true } })
    ).toBe("displeased");
    expect(settleTurnFace({})).toBe("calm");
  });
});

describe("faceForMessage", () => {
  it("流式强制 thinking", () => {
    const m = {
      id: 1,
      kind: "bot",
      text: "",
      streaming: true,
      faceState: "calm",
    } as ChatMessage;
    expect(faceForMessage(m)).toBe("thinking");
  });
});
