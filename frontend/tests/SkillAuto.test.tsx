import { render, screen, waitFor, fireEvent } from "@testing-library/react";
import { beforeEach, describe, expect, it, vi } from "vitest";
import type { SkillAutoCandidate, SkillView } from "@/lib/types";

const skillListMock = vi.fn();
const skillAutoGetEnabledMock = vi.fn();
const skillAutoCandidatesMock = vi.fn();
const skillAutoHistoryMock = vi.fn();
const skillAutoSetEnabledMock = vi.fn();
const skillExtractNowMock = vi.fn();
const skillAutoDismissMock = vi.fn();
const skillToggleMock = vi.fn();
const skillRemoveMock = vi.fn();
const skillAutoPruneDraftsMock = vi.fn();

vi.mock("@/lib/commands", () => ({
  humanizeAgentError: (e: unknown) => String(e),
  skillList: (...a: unknown[]) => skillListMock(...a),
  skillAutoGetEnabled: (...a: unknown[]) => skillAutoGetEnabledMock(...a),
  skillAutoCandidates: (...a: unknown[]) => skillAutoCandidatesMock(...a),
  skillAutoHistory: (...a: unknown[]) => skillAutoHistoryMock(...a),
  skillAutoSetEnabled: (...a: unknown[]) => skillAutoSetEnabledMock(...a),
  skillAutoPruneDrafts: (...a: unknown[]) => skillAutoPruneDraftsMock(...a),
  skillExtractNow: (...a: unknown[]) => skillExtractNowMock(...a),
  skillAutoDismiss: (...a: unknown[]) => skillAutoDismissMock(...a),
  skillToggle: (...a: unknown[]) => skillToggleMock(...a),
  skillRemove: (...a: unknown[]) => skillRemoveMock(...a),
}));

vi.mock("@/components/agent/SkillAddDialog", () => ({
  SkillAddDialog: () => null,
}));
vi.mock("@/components/agent/SkillPreviewDialog", () => ({
  SkillPreviewDialog: ({
    open,
    id,
    onEnable,
  }: {
    open: boolean;
    id: string | null;
    onEnable?: (id: string) => void;
  }) =>
    open && id ? (
      <div data-testid="skill-preview-open" data-id={id}>
        {onEnable ? (
          <button type="button" data-testid="skill-preview-enable" onClick={() => onEnable(id)}>
            启用此技能
          </button>
        ) : null}
      </div>
    ) : null,
}));

describe("SkillAuto management surface", () => {
  beforeEach(() => {
    skillListMock.mockReset();
    skillAutoGetEnabledMock.mockReset();
    skillAutoCandidatesMock.mockReset();
    skillAutoHistoryMock.mockReset();
    skillAutoSetEnabledMock.mockReset();
    skillExtractNowMock.mockReset();
    skillAutoDismissMock.mockReset();
    skillToggleMock.mockReset();
    skillRemoveMock.mockReset();
    skillAutoPruneDraftsMock.mockReset();
    skillAutoGetEnabledMock.mockResolvedValue(false);
    skillAutoCandidatesMock.mockResolvedValue([]);
    skillAutoHistoryMock.mockResolvedValue([]);
    skillListMock.mockResolvedValue([]);
    skillToggleMock.mockResolvedValue(undefined);
    skillAutoPruneDraftsMock.mockResolvedValue([]);
  });

  it("shows draft badge and source for auto-extracted packs", async () => {
    const draft: SkillView = {
      id: "auto-flow-abc",
      name: "查日程并汇总",
      description: "当用户要整理一份材料时使用",
      enabled: false,
      valid: true,
      autoExtracted: true,
      autoSource: "来源任务 t1 · 2026-11-24",
      autoConfidence: 0.8,
      autoConstraints: ["不要编造日期", "缺信息就列缺口"],
    };
    skillListMock.mockResolvedValue([draft]);
    const { SkillSection } = await import("@/components/agent/SkillSection");
    render(<SkillSection />);
    const hint = await screen.findByText(/待审阅 · 当用户要整理一份材料时使用/);
    expect(hint.textContent).toMatch(/不要编造日期/);
    expect(hint.textContent).toMatch(/缺信息就列缺口/);
    expect(hint.getAttribute("title")).toMatch(/来源任务 t1/);
    expect(screen.getByTestId("skill-auto-drafts")).toBeTruthy();
    expect(screen.getByTestId("skill-card")).toBeTruthy();
    expect(screen.getByRole("button", { name: "丢弃" })).toBeTruthy();
    expect(screen.queryByRole("button", { name: "启用" })).toBeNull();
    expect(screen.getByRole("button", { name: "预览" })).toBeTruthy();
    expect(screen.getByTestId("skill-preview-auto-flow-abc")).toBeTruthy();
    expect(screen.getByRole("button", { name: "添加技能" })).toBeTruthy();
    expect(screen.getByRole("button", { name: "从历史提取" })).toBeTruthy();
  });

  it("renders long unbroken chainKey without dropping the goal text", async () => {
    const cand: SkillAutoCandidate = {
      taskId: "task-long",
      goal: "帮忙看看黄山风景区的近七天天气",
      status: "done",
      okTools: 4,
      explicit: true,
      chainKey:
        "web_search×4>web_search×4>web_search×4>web_fetch×2>web_fetch×2",
      reason: "显式固化",
    };
    skillAutoCandidatesMock.mockResolvedValue([cand]);
    const { SkillSection } = await import("@/components/agent/SkillSection");
    render(<SkillSection />);
    await waitFor(() =>
      expect(screen.getByText("帮忙看看黄山风景区的近七天天气")).toBeTruthy(),
    );
    expect(screen.getByText(/显式固化 · web_search×4>/)).toBeTruthy();
  });

  it("extract opens draft preview for review before enable", async () => {
    const cand: SkillAutoCandidate = {
      taskId: "task-1",
      goal: "整理下载目录",
      status: "done",
      okTools: 2,
      explicit: false,
      chainKey: "fs_list>fs_read",
      reason: "模型提炼",
    };
    skillAutoCandidatesMock.mockResolvedValue([cand]);
    skillExtractNowMock.mockResolvedValue({ id: "auto-x", name: "整理下载" });
    skillListMock
      .mockResolvedValueOnce([])
      .mockResolvedValue([
        {
          id: "auto-x",
          name: "整理下载",
          description: "整理目录时使用",
          enabled: false,
          valid: true,
          autoExtracted: true,
        },
      ]);
    const { SkillSection } = await import("@/components/agent/SkillSection");
    render(<SkillSection />);
    await waitFor(() => expect(screen.getByText("整理下载目录")).toBeTruthy());
    fireEvent.click(screen.getByTestId("skill-extract-task-1"));
    await waitFor(() => expect(skillExtractNowMock).toHaveBeenCalledWith("task-1"));
    await waitFor(() => {
      const preview = screen.getByTestId("skill-preview-open");
      expect(preview.getAttribute("data-id")).toBe("auto-x");
    });
    fireEvent.click(screen.getByTestId("skill-preview-enable"));
    await waitFor(() => expect(skillToggleMock).toHaveBeenCalledWith("auto-x", true));
  });

  it("history scan lists a past task and extracts it", async () => {
    const cand: SkillAutoCandidate = {
      taskId: "hist-1",
      goal: "把方案补成可落盘的文档",
      status: "done",
      okTools: 2,
      explicit: false,
      chainKey: "web_fetch>fs_write",
      reason: "模型提炼",
    };
    skillAutoHistoryMock.mockResolvedValue([cand]);
    skillExtractNowMock.mockResolvedValue({ id: "auto-h", name: "补全方案" });
    const { SkillSection } = await import("@/components/agent/SkillSection");
    render(<SkillSection />);
    await waitFor(() => expect(screen.getByTestId("skill-history-open")).toBeTruthy());
    fireEvent.click(screen.getByTestId("skill-history-open"));
    await waitFor(() =>
      expect(screen.getByText("把方案补成可落盘的文档")).toBeTruthy(),
    );
    fireEvent.click(screen.getByTestId("skill-history-extract-hist-1"));
    await waitFor(() => expect(skillExtractNowMock).toHaveBeenCalledWith("hist-1"));
  });

  it("auto toggle persists via skillAutoSetEnabled", async () => {
    skillAutoSetEnabledMock.mockResolvedValue(undefined);
    const { SkillSection } = await import("@/components/agent/SkillSection");
    render(<SkillSection />);
    await waitFor(() => expect(screen.getByTestId("skill-auto-enabled")).toBeTruthy());
    fireEvent.click(screen.getByTestId("skill-auto-enabled"));
    await waitFor(() => expect(skillAutoSetEnabledMock).toHaveBeenCalledWith(true));
  });
});
