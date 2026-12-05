import { beforeEach, describe, expect, it, vi } from "vitest";
import { fireEvent, render, screen, waitFor } from "@testing-library/react";
import { McpToolsPanel } from "@/components/chat/McpToolsPanel";

const catalogMock = vi.fn();
const protocolMock = vi.fn();
const providerRef = vi.hoisted(() => ({ value: "cloud" as "cloud" | "ollama" }));

vi.mock("@/lib/commands", async (importOriginal) => {
  const orig = await importOriginal<typeof import("@/lib/commands")>();
  return {
    ...orig,
    mcpEnabledCatalog: (...a: unknown[]) => catalogMock(...a),
    mcpProtocolCatalog: (...a: unknown[]) => protocolMock(...a),
    humanizeAgentError: (e: unknown) => String(e),
  };
});

vi.mock("@/lib/stores/llmStore", () => ({
  useLlmStore: (sel: (s: { provider: string }) => unknown) =>
    sel({ provider: providerRef.value }),
}));

vi.mock("next/navigation", () => ({
  useRouter: () => ({ push: vi.fn() }),
}));

describe("McpToolsPanel", () => {
  beforeEach(() => {
    providerRef.value = "cloud";
    catalogMock.mockReset();
    protocolMock.mockReset();
    catalogMock.mockResolvedValue([
      {
        id: "s1",
        name: "Filesystem",
        transport: "stdio",
        remote: false,
        connected: true,
        tools: [
          {
            name: "list_dir",
            summary: "列目录",
            detail: "{}",
            access: "read",
            remote: false,
          },
        ],
      },
    ]);
    protocolMock.mockResolvedValue([
      {
        id: "s1",
        name: "Filesystem",
        transport: "stdio",
        connected: true,
        resources: [
          { uri: "file:///tmp/a.txt", name: "a.txt", description: null, mimeType: null },
        ],
        prompts: [
          {
            name: "summarize",
            title: "总结",
            description: "摘要模板",
            arguments: [],
          },
        ],
      },
    ]);
  });

  it("lists enabled tools in cloud mode and inserts on click", async () => {
    const onInsert = vi.fn();
    render(<McpToolsPanel open onClose={vi.fn()} onInsert={onInsert} />);
    expect(await screen.findByTestId("mcp-tools-panel")).toBeTruthy();
    expect(await screen.findByText("list_dir")).toBeTruthy();
    fireEvent.click(screen.getByText("list_dir"));
    expect(onInsert).toHaveBeenCalledWith("请使用 Filesystem/list_dir ");
  });

  it("shows cloud-only empty state for local provider", async () => {
    providerRef.value = "ollama";
    render(<McpToolsPanel open onClose={vi.fn()} onInsert={vi.fn()} />);
    expect(await screen.findByText(/仅在云端对话可用/)).toBeTruthy();
    expect(catalogMock).not.toHaveBeenCalled();
  });

  it("switches to resources and prompts tabs", async () => {
    render(<McpToolsPanel open onClose={vi.fn()} onInsert={vi.fn()} />);
    await screen.findByText("list_dir");
    fireEvent.click(screen.getByTestId("mcp-tab-resources"));
    expect(await screen.findByText("a.txt")).toBeTruthy();
    fireEvent.click(screen.getByTestId("mcp-tab-prompts"));
    expect(await screen.findByText("总结")).toBeTruthy();
    await waitFor(() => expect(protocolMock).toHaveBeenCalled());
  });

  it("filters tools by search query", async () => {
    render(<McpToolsPanel open onClose={vi.fn()} onInsert={vi.fn()} />);
    await screen.findByText("list_dir");
    fireEvent.change(screen.getByTestId("mcp-tools-search"), {
      target: { value: "nope-xyz" },
    });
    expect(await screen.findByText(/没有匹配/)).toBeTruthy();
  });
});
