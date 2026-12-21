import { beforeEach, describe, expect, it, vi } from "vitest";
import { fireEvent, render, screen, waitFor } from "@testing-library/react";
import { CloudOptinHost } from "@/components/CloudOptinHost";
import { ModelChip } from "@/components/chat/ModelChip";
import { useLlmStore } from "@/lib/stores/llmStore";
import { useUiStore } from "@/lib/stores/uiStore";
import type { CloudEntryView } from "@/lib/types";

vi.mock("next/navigation", () => ({
  useRouter: () => ({ push: vi.fn(), back: vi.fn() }),
}));

const entry: CloudEntryView = {
  id: "c1",
  name: "DeepSeek",
  kind: "custom",
  baseUrl: "https://api.deepseek.com/v1",
  model: "deepseek-chat",
  maskedKey: "••••9f3a",
};

let activateCloud: ReturnType<typeof vi.fn>;
let activateId: ReturnType<typeof vi.fn>;

beforeEach(() => {
  activateCloud = vi.fn().mockResolvedValue(true);
  activateId = vi.fn().mockResolvedValue(true);
  useLlmStore.setState({
    loaded: true,
    provider: "ollama",
    activeId: "ollama:qwen3.5:2b",
    localModel: "qwen3.5:2b",
    installed: [{ name: "qwen3.5:2b", sizeBytes: 1, modified: "" }],
    cloudEntries: [entry],
    testingId: null,
    activateCloud,
    activateId,
  } as never);
  useUiStore.setState({ cloudOptinAcked: false, cloudOptinIntent: null });
});

function renderChip() {
  return render(
    <>
      <ModelChip />
      <CloudOptinHost />
    </>
  );
}

describe("ModelChip 云端 opt-in", () => {
  it("首次切云端先弹警示，不立刻 activate", () => {
    renderChip();
    fireEvent.click(screen.getByRole("button", { name: "切换模型" }));
    fireEvent.click(screen.getByRole("menuitemradio", { name: /云端 · DeepSeek/ }));
    expect(screen.getByRole("dialog", { name: /切换到云端模型/ })).toBeTruthy();
    expect(activateCloud).not.toHaveBeenCalled();
  });

  it("确认后才切云端", async () => {
    renderChip();
    fireEvent.click(screen.getByRole("button", { name: "切换模型" }));
    fireEvent.click(screen.getByRole("menuitemradio", { name: /云端 · DeepSeek/ }));
    fireEvent.click(screen.getByRole("button", { name: "我知道了，切" }));
    await waitFor(() => expect(activateCloud).toHaveBeenCalledWith("c1"));
    expect(useUiStore.getState().cloudOptinAcked).toBe(true);
  });

  it("已确认则直接切，不再弹窗", async () => {
    useUiStore.setState({ cloudOptinAcked: true });
    renderChip();
    fireEvent.click(screen.getByRole("button", { name: "切换模型" }));
    fireEvent.click(screen.getByRole("menuitemradio", { name: /云端 · DeepSeek/ }));
    expect(screen.queryByRole("dialog", { name: /切换到云端模型/ })).toBeNull();
    await waitFor(() => expect(activateCloud).toHaveBeenCalledWith("c1"));
  });
});
