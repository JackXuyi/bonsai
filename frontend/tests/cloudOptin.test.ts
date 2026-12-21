import { beforeEach, describe, expect, it, vi } from "vitest";
import { requestCloudActivate } from "@/lib/cloudOptin";
import { useLlmStore } from "@/lib/stores/llmStore";
import { useUiStore } from "@/lib/stores/uiStore";

let activateCloud: ReturnType<typeof vi.fn>;

beforeEach(() => {
  activateCloud = vi.fn().mockResolvedValue(true);
  useLlmStore.setState({ activateCloud } as never);
  useUiStore.setState({ cloudOptinAcked: false, cloudOptinIntent: null });
});

describe("requestCloudActivate", () => {
  it("未确认时只挂起意图", () => {
    requestCloudActivate("c1");
    expect(useUiStore.getState().cloudOptinIntent).toEqual({
      type: "activate",
      entryId: "c1",
    });
    expect(activateCloud).not.toHaveBeenCalled();
  });

  it("已确认则直接切换", () => {
    useUiStore.setState({ cloudOptinAcked: true });
    requestCloudActivate("c1");
    expect(activateCloud).toHaveBeenCalledWith("c1");
    expect(useUiStore.getState().cloudOptinIntent).toBeNull();
  });
});
