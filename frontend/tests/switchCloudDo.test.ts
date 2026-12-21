import { beforeEach, describe, expect, it, vi } from "vitest";

const activateCloud = vi.fn(async () => true);
const activateId = vi.fn(async () => true);
const sessionSetRunMode = vi.fn(async () => undefined);
const load = vi.fn(async () => undefined);
const toast = vi.fn();
const openCloudOptin = vi.fn();
let acked = true;

vi.mock("@/lib/tauriInvoke", () => ({
  inTauri: true,
}));

vi.mock("@/lib/commands", () => ({
  sessionSetRunMode: (...args: unknown[]) => sessionSetRunMode(...args),
}));

vi.mock("@/lib/stores/uiStore", () => ({
  toast: (...args: unknown[]) => toast(...args),
  useUiStore: {
    getState: () => ({
      cloudOptinAcked: acked,
      openCloudOptin,
    }),
  },
}));

vi.mock("@/lib/cloudOptin", () => ({
  requestCloudOptin: (intent: unknown) => openCloudOptin(intent),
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
    acked = true;
    activateCloud.mockReset().mockResolvedValue(true);
    sessionSetRunMode.mockClear();
    load.mockClear();
    toast.mockClear();
    openCloudOptin.mockClear();
  });

  it("activates cloud and sets run_mode do", async () => {
    const r = await switchCloudAndDo("default");
    expect(r).toEqual({ ok: true });
    expect(activateCloud).toHaveBeenCalledWith("c1");
    expect(sessionSetRunMode).toHaveBeenCalledWith("default", "do");
    expect(load).toHaveBeenCalled();
    expect(toast).toHaveBeenCalledWith("已切到云端并设为「做」");
  });

  it("returns no_session without id", async () => {
    const r = await switchCloudAndDo(null);
    expect(r).toEqual({ ok: false, reason: "no_session" });
  });

  it("未确认 opt-in 时挂起弹窗，不切换", async () => {
    acked = false;
    const r = await switchCloudAndDo("default");
    expect(r).toEqual({ ok: false, reason: "need_optin" });
    expect(openCloudOptin).toHaveBeenCalledWith({
      type: "switch_do",
      sessionId: "default",
    });
    expect(activateCloud).not.toHaveBeenCalled();
    expect(toast).not.toHaveBeenCalled();
  });

  it("activate 失败时不误报成功、不改 run_mode", async () => {
    activateCloud.mockResolvedValue(false);
    const r = await switchCloudAndDo("default");
    expect(r).toEqual({ ok: false, reason: "error" });
    expect(sessionSetRunMode).not.toHaveBeenCalled();
    expect(toast).not.toHaveBeenCalledWith("已切到云端并设为「做」");
  });
});
