import { beforeEach, describe, expect, it, vi } from "vitest";
import { fireEvent, render, screen, waitFor } from "@testing-library/react";

// inTauri 在模块加载时求值，必须先于导入定义 Tauri 运行时标记
vi.hoisted(() => {
  Object.defineProperty(window, "__TAURI_INTERNALS__", {
    value: { invoke: () => Promise.resolve(null) },
    writable: true,
  });
});

import { WebCard } from "@/components/tools/WebCard";
import type { WebStatus } from "@/lib/types";

const statusMock = vi.fn();
const setConfigMock = vi.fn();
const toastMock = vi.fn();

vi.mock("@/lib/commands", async (importOriginal) => {
  const orig = await importOriginal<typeof import("@/lib/commands")>();
  return {
    ...orig,
    webStatus: () => statusMock(),
    webSetConfig: (opts: Partial<WebStatus> & { deepseek_api_key?: string }) =>
      setConfigMock(opts),
  };
});

vi.mock("@/lib/stores/uiStore", () => ({
  toast: (...args: unknown[]) => toastMock(...args),
  useUiStore: (sel: (s: { windowShownAt: number }) => unknown) =>
    sel({ windowShownAt: 0 }),
}));

function fixture(over: Partial<WebStatus> = {}): WebStatus {
  return {
    enabled: false,
    search_provider: "duckduckgo",
    has_deepseek_api_key: false,
    deepseek_base_url: "https://api.deepseek.com",
    ...over,
  };
}

/** patch 语义：未出现的字段保持 current。 */
function installStatefulMocks(initial: WebStatus) {
  let current = initial;
  statusMock.mockImplementation(async () => current);
  setConfigMock.mockImplementation(
    async (opts: Partial<WebStatus> & { deepseek_api_key?: string }) => {
      current = {
        ...current,
        ...(opts.enabled !== undefined ? { enabled: opts.enabled } : {}),
        ...(opts.search_provider !== undefined
          ? { search_provider: opts.search_provider }
          : {}),
        ...(opts.deepseek_base_url !== undefined
          ? { deepseek_base_url: opts.deepseek_base_url }
          : {}),
        ...(opts.deepseek_api_key !== undefined
          ? { has_deepseek_api_key: opts.deepseek_api_key.length > 0 }
          : {}),
      };
      return current;
    }
  );
}

beforeEach(() => {
  for (const m of [statusMock, setConfigMock, toastMock]) {
    m.mockReset();
  }
  installStatefulMocks(fixture());
});

describe("WebCard", () => {
  it("默认关：未开启提示 + 知情外发文案可见", async () => {
    render(<WebCard active />);
    await waitFor(() => expect(statusMock).toHaveBeenCalled());
    const card = screen.getByTestId("web-card");
    await waitFor(() =>
      expect(card.textContent).toContain("Web 检索未开启（默认关闭）")
    );
    expect(card.textContent).toContain("发送给已配置的云端模型");
    expect(card.textContent).toContain("不会编造搜索结果");
  });

  it("开启后状态行切换；开关透传 setConfig", async () => {
    installStatefulMocks(fixture({ enabled: true }));
    render(<WebCard active />);
    await waitFor(() =>
      expect(screen.getByTestId("web-card").textContent).toContain(
        "已开启 · DuckDuckGo · 可搜索网页并总结"
      )
    );
    const toggle = screen
      .getByTestId("web-card")
      .querySelector('input[type="checkbox"]') as HTMLInputElement;
    expect(toggle.checked).toBe(true);
    fireEvent.click(toggle);
    await waitFor(() =>
      expect(setConfigMock).toHaveBeenCalledWith({ enabled: false })
    );
    await waitFor(() =>
      expect(screen.getByTestId("web-card").textContent).toContain("默认关闭")
    );
  });

  it("切到 DeepSeek 显示独立 Key 区；缺 key 危险态", async () => {
    installStatefulMocks(fixture({ enabled: true }));
    render(<WebCard active />);
    await waitFor(() => screen.getByTestId("web-provider-deepseek"));
    fireEvent.click(screen.getByTestId("web-provider-deepseek"));
    await waitFor(() =>
      expect(setConfigMock).toHaveBeenCalledWith({
        search_provider: "deepseek",
      })
    );
    await waitFor(() =>
      expect(screen.getByTestId("web-deepseek-fields")).toBeTruthy()
    );
    await waitFor(() =>
      expect(screen.getByTestId("web-card").textContent).toContain(
        "DeepSeek Search 未配置 API Key"
      )
    );
    expect(screen.getByTestId("web-card").textContent).toContain(
      "与「云端模型」里的 DeepSeek 配置无关"
    );
  });

  it("状态读取失败显式降级，不假装正常", async () => {
    statusMock.mockRejectedValue("boom");
    render(<WebCard active />);
    await waitFor(() =>
      expect(screen.getByTestId("web-card").textContent).toContain(
        "状态读取失败"
      )
    );
  });

  it("设置失败走 toast 提示", async () => {
    installStatefulMocks(fixture({ enabled: true }));
    render(<WebCard active />);
    const toggle = await screen
      .findByTestId("web-card")
      .then(
        (c) => c.querySelector('input[type="checkbox"]') as HTMLInputElement
      );
    setConfigMock.mockRejectedValue("boom");
    fireEvent.click(toggle);
    await waitFor(() =>
      expect(toastMock).toHaveBeenCalledWith("Web 检索设置失败")
    );
  });
});
