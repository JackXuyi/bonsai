import { beforeEach, describe, expect, it, vi } from "vitest";
import { fireEvent, render, screen, waitFor } from "@testing-library/react";
import { McpOAuthControls } from "@/components/agent/McpOAuthControls";
import type { McpServerRow } from "@/lib/types";

const statusMock = vi.fn();
const loginMock = vi.fn();
const logoutMock = vi.fn();

vi.mock("@/lib/commands", async (importOriginal) => {
  const orig = await importOriginal<typeof import("@/lib/commands")>();
  return {
    ...orig,
    mcpOauthStatus: (...a: unknown[]) => statusMock(...a),
    mcpOauthLogin: (...a: unknown[]) => loginMock(...a),
    mcpOauthLogout: (...a: unknown[]) => logoutMock(...a),
    humanizeAgentError: (e: unknown) => String(e),
  };
});

vi.mock("@/lib/tauriListen", () => ({
  useTauriEvent: () => {},
}));

const row: McpServerRow = {
  id: "s1",
  name: "Remote",
  transport: "http",
  args: [],
  headers: [],
  env: [],
  enabled: true,
  toolCount: 0,
  status: "ready",
  oauthClientId: "client",
  oauthScopes: "mcp",
  oauthStatus: "none",
};

describe("McpOAuthControls", () => {
  beforeEach(() => {
    statusMock.mockReset().mockResolvedValue({
      serverId: "s1",
      status: "none",
      scope: "mcp",
      clientId: "client",
    });
    loginMock.mockReset().mockResolvedValue({
      serverId: "s1",
      status: "logged_in",
      scope: "mcp",
      clientId: "client",
    });
    logoutMock.mockReset().mockResolvedValue(undefined);
  });

  it("shows login and calls oauth login", async () => {
    render(<McpOAuthControls row={row} />);
    expect(await screen.findByTestId("mcp-oauth-s1")).toBeTruthy();
    fireEvent.click(screen.getByRole("button", { name: "登录" }));
    await waitFor(() => expect(loginMock).toHaveBeenCalledWith("s1"));
    expect(await screen.findByText("已登录")).toBeTruthy();
  });
});
