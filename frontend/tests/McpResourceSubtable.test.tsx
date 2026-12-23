import { beforeEach, describe, expect, it, vi } from "vitest";
import { render, screen } from "@testing-library/react";
import { McpResourceSubtable } from "@/components/agent/McpResourceSubtable";

const resourcesMock = vi.fn();

vi.mock("@/lib/commands", async (importOriginal) => {
  const orig = await importOriginal<typeof import("@/lib/commands")>();
  return {
    ...orig,
    mcpServerResources: (...a: unknown[]) => resourcesMock(...a),
    humanizeAgentError: (e: unknown) => String(e),
  };
});

describe("McpResourceSubtable", () => {
  beforeEach(() => {
    resourcesMock.mockReset();
    resourcesMock.mockResolvedValue([
      { uri: "file:///tmp/notes.md", name: "notes", description: null, mimeType: null },
    ]);
  });

  it("lists resources for a server", async () => {
    render(<McpResourceSubtable serverId="s1" />);
    const table = await screen.findByTestId("resources-of-s1");
    expect(table.className).toContain("border-0");
    expect(table.className).toContain("border-t");
    expect(table.className).toContain("border-dashed");
    expect(screen.getByText("notes")).toBeTruthy();
    expect(screen.getByText("file:///tmp/notes.md")).toBeTruthy();
  });

  it("资源拉取失败时错误留在卡片内并可换行", async () => {
    resourcesMock.mockRejectedValue("连接失败: 内部错误");
    render(<McpResourceSubtable serverId="s1" />);
    const alert = await screen.findByRole("alert");
    expect(alert.textContent).toContain("连接失败: 内部错误");
    expect(alert.className).toContain("break-words");
  });
});
