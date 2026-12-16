import { beforeEach, describe, expect, it, vi } from "vitest";

const activateCloud = vi.fn(async () => true);
const activateId = vi.fn(async () => true);
const sessionSetRunMode = vi.fn(async () => undefined);
const load = vi.fn(async () => undefined);
const toast = vi.fn();

vi.mock("@/lib/tauriInvoke", () => ({
  inTauri: true,
}));

vi.mock("@/lib/commands", () => ({
  sessionSetRunMode: (...args: unknown[]) => sessionSetRunMode(...args),
}));

vi.mock("@/lib/stores/uiStore", () => ({
  toast: (...args: unknown[]) => toast(...args),
}));

vi.mock("@/lib/stores/sessionStore", () => ({
  useSessionStore: {
    getState: () => ({ load }),
  },
}));

vi.mock("@/lib/stores/llmStore", () => ({
  useLlmStore: {
    getState: () => ({
      cloudEntries: [{ id: "c1", name: "DeepSeek" }],
      provider: "ollama",
      activeId: "ollama:qwen",
      activateCloud,
      activateId,
    }),
  },
}));

import { switchCloudAndDo } from "@/lib/switchCloudDo";

describe("switchCloudAndDo", () => {
  beforeEach(() => {
    activateCloud.mockClear();
    sessionSetRunMode.mockClear();
    load.mockClear();
    toast.mockClear();
  });

  it("activates cloud and sets run_mode do", async () => {
    const r = await switchCloudAndDo("default");
    expect(r).toEqual({ ok: true });
    expect(activateCloud).toHaveBeenCalledWith("c1");
    expect(sessionSetRunMode).toHaveBeenCalledWith("default", "do");
    expect(load).toHaveBeenCalled();
  });

  it("returns no_session without id", async () => {
    const r = await switchCloudAndDo(null);
    expect(r).toEqual({ ok: false, reason: "no_session" });
  });
});
