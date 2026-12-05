import { beforeEach, describe, expect, it, vi } from "vitest";
import { fireEvent, render, screen, waitFor } from "@testing-library/react";
import { McpElicitationDialog } from "@/components/agent/McpElicitationDialog";
import type { McpElicitationEvent } from "@/lib/types/agent";

const replyMock = vi.fn();

vi.mock("@/lib/commands", async (importOriginal) => {
  const orig = await importOriginal<typeof import("@/lib/commands")>();
  return {
    ...orig,
    mcpElicitationReply: (...a: unknown[]) => replyMock(...a),
  };
});

vi.mock("@/lib/tauriListen", () => ({
  useTauriEvent: () => {},
}));

vi.mock("@/lib/stores/uiStore", () => ({
  toast: vi.fn(),
}));

const base: McpElicitationEvent = {
  id: 7,
  mode: "form",
  message: "请提供邮箱",
  waitSecs: 120,
  serverName: "Demo",
  schema: {
    type: "object",
    required: ["email"],
    properties: {
      email: { type: "string", format: "email", title: "邮箱" },
      newsletter: { type: "boolean", title: "订阅", default: false },
      password: { type: "string", title: "密码", sensitive: true },
    },
  },
};

describe("McpElicitationDialog", () => {
  beforeEach(() => {
    replyMock.mockReset().mockResolvedValue(true);
  });

  it("renders fields and accepts with content", async () => {
    render(<McpElicitationDialog initial={base} />);
    expect(screen.getByTestId("mcp-elicit-dialog")).toBeTruthy();
    expect(screen.getByText(/来自 MCP/)).toBeTruthy();
    expect(screen.getByText(/敏感字段已禁用/)).toBeTruthy();

    fireEvent.change(screen.getByTestId("mcp-elicit-field-email"), {
      target: { value: "a@b.c" },
    });
    fireEvent.click(screen.getByTestId("mcp-elicit-accept"));

    await waitFor(() => {
      expect(replyMock).toHaveBeenCalledWith(
        7,
        "accept",
        expect.objectContaining({ email: "a@b.c", newsletter: false }),
      );
    });
  });

  it("decline does not send content", async () => {
    render(<McpElicitationDialog initial={base} />);
    fireEvent.click(screen.getByTestId("mcp-elicit-decline"));
    await waitFor(() => {
      expect(replyMock).toHaveBeenCalledWith(7, "decline", undefined);
    });
  });

  it("blocks accept when required empty", async () => {
    render(<McpElicitationDialog initial={base} />);
    fireEvent.click(screen.getByTestId("mcp-elicit-accept"));
    expect(await screen.findByTestId("mcp-elicit-error")).toBeTruthy();
    expect(replyMock).not.toHaveBeenCalled();
  });
});
