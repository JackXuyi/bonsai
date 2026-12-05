import { beforeEach, describe, expect, it, vi } from "vitest";
import { fireEvent, render, screen, waitFor } from "@testing-library/react";
import { McpElicitationDialog } from "@/components/agent/McpElicitationDialog";
import type { McpElicitationEvent } from "@/lib/types/agent";

const replyMock = vi.fn();
const openMock = vi.fn();

vi.mock("@/lib/commands", async (importOriginal) => {
  const orig = await importOriginal<typeof import("@/lib/commands")>();
  return {
    ...orig,
    mcpElicitationReply: (...a: unknown[]) => replyMock(...a),
    mcpOpenExternalUrl: (...a: unknown[]) => openMock(...a),
  };
});

vi.mock("@/lib/tauriListen", () => ({
  useTauriEvent: () => {},
}));

vi.mock("@/lib/stores/uiStore", () => ({
  toast: vi.fn(),
}));

const urlEv: McpElicitationEvent = {
  id: 9,
  mode: "url",
  message: "请完成登录",
  waitSecs: 120,
  host: "auth.example.com",
  url: "https://auth.example.com/login",
  schema: { type: "object", properties: {} },
};

describe("McpElicitationDialog url mode", () => {
  beforeEach(() => {
    replyMock.mockReset().mockResolvedValue(true);
    openMock.mockReset().mockResolvedValue(undefined);
  });

  it("opens browser then accepts", async () => {
    render(<McpElicitationDialog initial={urlEv} />);
    expect(screen.getByText("https://auth.example.com/login")).toBeTruthy();
    fireEvent.click(screen.getByTestId("mcp-elicit-accept"));
    await waitFor(() => {
      expect(openMock).toHaveBeenCalledWith("https://auth.example.com/login");
      expect(replyMock).toHaveBeenCalledWith(9, "accept", undefined);
    });
  });
});
