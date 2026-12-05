import { beforeEach, describe, expect, it, vi } from "vitest";
import { fireEvent, render, screen, waitFor } from "@testing-library/react";
import { McpRootsConfirmDialog } from "@/components/agent/McpRootsConfirmDialog";
import type { McpRootsRequestEvent } from "@/lib/types/agent";

const replyMock = vi.fn();
const pickMock = vi.fn();

vi.mock("@/lib/commands", async (importOriginal) => {
  const orig = await importOriginal<typeof import("@/lib/commands")>();
  return {
    ...orig,
    mcpRootsReply: (...a: unknown[]) => replyMock(...a),
    fsPickDirectory: (...a: unknown[]) => pickMock(...a),
  };
});

vi.mock("@/lib/tauriListen", () => ({
  useTauriEvent: () => {},
}));

vi.mock("@/lib/stores/uiStore", () => ({
  toast: vi.fn(),
}));

const base: McpRootsRequestEvent = {
  id: 3,
  serverId: "s1",
  serverName: "FS",
  suggested: ["/tmp/a"],
  waitSecs: 120,
};

describe("McpRootsConfirmDialog", () => {
  beforeEach(() => {
    replyMock.mockReset().mockResolvedValue(true);
    pickMock.mockReset().mockResolvedValue("/tmp/b");
  });

  it("allows selected paths", async () => {
    render(<McpRootsConfirmDialog initial={base} />);
    expect(screen.getByTestId("mcp-roots-dialog")).toBeTruthy();
    fireEvent.click(screen.getByTestId("mcp-roots-allow"));
    await waitFor(() => {
      expect(replyMock).toHaveBeenCalledWith(3, true, ["/tmp/a"], "s1");
    });
  });

  it("deny without paths", async () => {
    render(<McpRootsConfirmDialog initial={base} />);
    fireEvent.click(screen.getByTestId("mcp-roots-deny"));
    await waitFor(() => {
      expect(replyMock).toHaveBeenCalledWith(3, false, undefined, "s1");
    });
  });

  it("adds directory from picker", async () => {
    render(<McpRootsConfirmDialog initial={base} />);
    fireEvent.click(screen.getByTestId("mcp-roots-add"));
    expect(await screen.findByText("/tmp/b")).toBeTruthy();
  });
});
