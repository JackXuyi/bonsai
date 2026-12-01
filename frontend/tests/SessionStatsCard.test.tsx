import { cleanup, fireEvent, render, screen, waitFor } from "@testing-library/react";
import { afterEach, describe, expect, it, vi } from "vitest";
import { SessionStatsCard } from "@/components/settings/SessionStatsCard";
import { useSessionStatsStore } from "@/lib/stores/useSessionStatsStore";

const getMock = vi.fn();
const setMock = vi.fn();

vi.mock("@/lib/tauriInvoke", () => ({
  inTauri: true,
}));

vi.mock("@/lib/commands", () => ({
  sessionStatsUiGet: () => getMock(),
  sessionStatsUiSet: (enabled: boolean) => setMock(enabled),
}));

afterEach(() => {
  cleanup();
  getMock.mockReset();
  setMock.mockReset();
  useSessionStatsStore.setState({ enabled: true });
});

describe("SessionStatsCard", () => {
  it("loads the switch and writes it back", async () => {
    getMock.mockResolvedValue(true);
    setMock.mockResolvedValue(false);
    render(<SessionStatsCard />);
    const box = await screen.findByTestId("session-stats-toggle");
    await waitFor(() => expect((box as HTMLInputElement).checked).toBe(true));
    fireEvent.click(box);
    await waitFor(() => expect(setMock).toHaveBeenCalledWith(false));
    expect(useSessionStatsStore.getState().enabled).toBe(false);
  });
});
