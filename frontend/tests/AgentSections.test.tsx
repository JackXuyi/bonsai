import { beforeEach, describe, expect, it, vi } from "vitest";
import { fireEvent, render, screen, waitFor } from "@testing-library/react";
import { McpSection } from "@/components/agent/McpSection";
import type { DiscoveredServer, McpServerRow, SkillView, ToolCallRecord } from "@/lib/types";

const row: McpServerRow = {
  id: "srv1",
  name: "文件检索",
  transport: "http",
  command: null,
  args: [],
  url: "https://mcp.example.com/v1",
  headers: [["Authorization", "••••9f3a"]],
  env: [],
  enabled: false,
  toolCount: 3,
  toolCacheAt: "2026-11-20T10:00:00Z",
  status: "disconnected",
  statusDetail: null,
  oauthClientId: "cid",
  oauthScopes: "mcp",
  oauthStatus: "none",
  envFile: null,
};

const listMock = vi.fn().mockResolvedValue<McpServerRow[]>([row]);
const toggleMock = vi.fn().mockResolvedValue(undefined);
const saveMock = vi.fn().mockResolvedValue("srv1");
const skillListMock = vi.fn().mockResolvedValue<SkillView[]>([]);
const recordsMock = vi.fn().mockResolvedValue<ToolCallRecord[]>([]);
const approvalGetMock = vi.fn().mockResolvedValue<"auto" | "ask">("auto");
const approvalSetMock = vi.fn().mockResolvedValue(undefined);
const budgetGetMock = vi.fn().mockResolvedValue({
  toolCapEnabled: false,
  requestCapEnabled: false,
  toolCap: 32,
  requestCap: 32,
});
const budgetSetMock = vi.fn().mockResolvedValue(undefined);
const routerGetMock = vi.fn().mockResolvedValue(false);
const routerSetMock = vi.fn().mockResolvedValue(undefined);
const scanMock = vi.fn().mockResolvedValue<DiscoveredServer[]>([]);
const importMock = vi.fn().mockResolvedValue({ inserted: 0, skipped: 0 });
const testMock = vi.fn().mockResolvedValue(3);
const toolsMock = vi.fn().mockResolvedValue<
  { name: string; summary: string; detail: string; kind: "mcp" | "skill" | "builtin"; remote: boolean }[]
>([]);
const builtinMock = vi.fn().mockResolvedValue<
  { name: string; summary: string; detail: string; kind: "mcp" | "skill" | "builtin"; remote: boolean }[]
>([]);

vi.mock("@/lib/commands", async (importOriginal) => {
  const orig = await importOriginal<typeof import("@/lib/commands")>();
  return {
    ...orig,
    mcpServerList: (...args: unknown[]) => listMock(...args),
    mcpServerToggle: (...args: unknown[]) => toggleMock(...args),
    mcpServerSave: (...args: unknown[]) => saveMock(...args),
    mcpServerRemove: vi.fn().mockResolvedValue(undefined),
    mcpServerTest: (...args: unknown[]) => testMock(...args),
    mcpServerTools: (...args: unknown[]) => toolsMock(...args),
    mcpServerResources: vi.fn().mockResolvedValue([]),
    builtinToolsList: (...args: unknown[]) => builtinMock(...args),
    skillList: (...args: unknown[]) => skillListMock(...args),
    skillToggle: vi.fn().mockResolvedValue(undefined),
    skillRemove: vi.fn().mockResolvedValue(undefined),
    skillAutoGetEnabled: vi.fn().mockResolvedValue(false),
    skillAutoCandidates: vi.fn().mockResolvedValue([]),
    skillAutoSetEnabled: vi.fn().mockResolvedValue(undefined),
    skillExtractNow: vi.fn().mockResolvedValue({ id: "x", name: "x" }),
    skillAutoDismiss: vi.fn().mockResolvedValue(undefined),
    toolCallRecords: (...args: unknown[]) => recordsMock(...args),
    agentApprovalGet: (...args: unknown[]) => approvalGetMock(...args),
    agentApprovalSet: (...args: unknown[]) => approvalSetMock(...args),
    agentBudgetGet: (...args: unknown[]) => budgetGetMock(...args),
    agentBudgetSet: (...args: unknown[]) => budgetSetMock(...args),
    agentRouterGet: (...args: unknown[]) => routerGetMock(...args),
    agentRouterSet: (...args: unknown[]) => routerSetMock(...args),
    mcpDiscoverScan: (...args: unknown[]) => scanMock(...args),
    mcpDiscoverImport: (...args: unknown[]) => importMock(...args),
    mcpLogsList: vi.fn().mockResolvedValue([]),
    mcpLogsClear: vi.fn().mockResolvedValue(undefined),
    mcpConfigExport: vi.fn().mockResolvedValue('{"mcpServers":{}}'),
    mcpConfigPreview: vi.fn().mockResolvedValue([]),
    mcpConfigImport: vi.fn().mockResolvedValue({ inserted: 0, skipped: 0 }),
    mcpOauthStatus: vi.fn().mockResolvedValue({
      serverId: "srv1",
      status: "none",
      scope: null,
      clientId: "cid",
    }),
    mcpOauthLogin: vi.fn().mockResolvedValue({
      serverId: "srv1",
      status: "logged_in",
      scope: "mcp",
      clientId: "cid",
    }),
    mcpOauthLogout: vi.fn().mockResolvedValue(undefined),
  };
});

beforeEach(() => {
  listMock.mockClear().mockResolvedValue([row]);
  toggleMock.mockClear();
  saveMock.mockClear();
  approvalGetMock.mockClear().mockResolvedValue("auto");
  approvalSetMock.mockClear();
  budgetGetMock.mockClear().mockResolvedValue({
    toolCapEnabled: false,
    requestCapEnabled: false,
    toolCap: 32,
    requestCap: 32,
  });
  budgetSetMock.mockClear();
  routerGetMock.mockClear().mockResolvedValue(false);
  routerSetMock.mockClear();
  scanMock.mockClear().mockResolvedValue<DiscoveredServer[]>([]);
  importMock.mockClear().mockResolvedValue({ inserted: 0, skipped: 0 });
  testMock.mockClear().mockResolvedValue(3);
  toolsMock.mockClear().mockResolvedValue([
    { name: "read_file", summary: "读文件", detail: "{}", kind: "mcp", remote: false, access: "read" },
    { name: "list_dir", summary: "列目录", detail: "{}", kind: "mcp", remote: false, access: "read" },
  ]);
  builtinMock.mockClear().mockResolvedValue([
    {
      name: "memory_search",
      summary: "翻找过往聊天与长期记忆（不是日程/邮件/本机屏幕；本地）",
      detail: "{}",
      kind: "builtin",
      remote: false,
      access: "read",
    },
    {
      name: "fs_write",
      summary: "在授权目录内新建文本文件",
      detail: "{}",
      kind: "builtin",
      remote: false,
      access: "ask",
    },
  ]);
});

describe("McpSection", () => {
  it("renders rows with transport badge and actions", async () => {
    render(<McpSection />);
    await waitFor(() => expect(screen.getByText("文件检索")).toBeTruthy());
    expect(screen.getByText(/3 工具/)).toBeTruthy();
    expect(screen.getByTestId("mcp-card")).toBeTruthy();
    expect(screen.getByText("启用")).toBeTruthy();
    expect(screen.queryByRole("button", { name: "测试" })).toBeNull();
    expect(screen.getByRole("button", { name: "编辑" })).toBeTruthy();
    expect(screen.getByRole("button", { name: "删除" })).toBeTruthy();
    expect(screen.getByRole("button", { name: "接入" })).toBeTruthy();
    expect(screen.getByRole("button", { name: "扫描本机" })).toBeTruthy();
    expect(screen.getByRole("button", { name: "导入配置" })).toBeTruthy();
    expect(screen.getByRole("button", { name: "导出" })).toBeTruthy();
  });

  it("已启用 pane 不列出未启用的 MCP", async () => {
    render(<McpSection pane="enabled" />);
    await waitFor(() => expect(screen.getByText("还没有已启用的 MCP。")).toBeTruthy());
    expect(screen.queryByText("文件检索")).toBeNull();
  });

  it("toggling enable calls the command", async () => {
    render(<McpSection />);
    await waitFor(() => screen.getByText("启用"));
    fireEvent.click(screen.getByText("启用"));
    await waitFor(() => expect(toggleMock).toHaveBeenCalledWith("srv1", true));
  });

  it("form shows the privacy hint for http transport", async () => {
    render(<McpSection />);
    await waitFor(() => screen.getByText("文件检索")); // flush the initial load inside act
    fireEvent.click(screen.getByRole("button", { name: "接入" }));
    fireEvent.click(screen.getByText("http（远程）"));
    const hint = screen.getByTestId("privacy-hint");
    expect(hint.textContent).toContain("外部服务");
  });

  it("form switches fields between stdio and http", async () => {
    render(<McpSection />);
    await waitFor(() => screen.getByText("文件检索"));
    fireEvent.click(screen.getByRole("button", { name: "接入" }));
    expect(screen.getByPlaceholderText(/mcp-server-fs/)).toBeTruthy();
    fireEvent.click(screen.getByText("http（远程）"));
    expect(screen.getByPlaceholderText(/mcp\.example\.com/)).toBeTruthy();
    expect(screen.queryByPlaceholderText(/mcp-server-fs/)).toBeNull();
  });

  it("scan modal lists candidates and imports selected signatures", async () => {
    const candNew: DiscoveredServer = {
      name: "prune",
      transport: "stdio",
      command: "/bin/prune",
      args: ["mcp"],
      url: null,
      headers: [],
      env: [],
      source: "cursor",
      signature: "stdio|/bin/prune|mcp",
      imported: false,
    };
    const candDone: DiscoveredServer = {
      name: "followup",
      transport: "http",
      command: null,
      args: [],
      url: "https://api.followup.us/api/v1/mcp",
      headers: [],
      env: [],
      source: "claude-code",
      signature: "http|https://api.followup.us/api/v1/mcp",
      imported: true,
    };
    scanMock.mockResolvedValue([candNew, candDone]);
    importMock.mockResolvedValue({ inserted: 1, skipped: 0 });
    render(<McpSection />);
    await waitFor(() => screen.getByText("文件检索")); // flush initial load inside act
    fireEvent.click(screen.getByRole("button", { name: "扫描本机" }));
    await waitFor(() => expect(screen.getByTestId("scan-modal")).toBeTruthy());
    expect(scanMock).toHaveBeenCalledTimes(1);
    expect(screen.getAllByTestId("scan-row").length).toBe(2);
    // 已导入的候选勾选框禁用且标了「已导入」
    const doneBox = screen.getByLabelText("选择 followup") as HTMLInputElement;
    expect(doneBox.disabled).toBe(true);
    expect(screen.getByText(/已导入/)).toBeTruthy();
    // 导入只带未导入的 signature
    fireEvent.click(screen.getByText(/导入选中/));
    await waitFor(() =>
      expect(importMock).toHaveBeenCalledWith(["stdio|/bin/prune|mcp"])
    );
    // 导入成功后重扫刷新 imported 标记
    await waitFor(() => expect(scanMock).toHaveBeenCalledTimes(2));
    expect(screen.getByText(/已导入 1 条/)).toBeTruthy();
  });

  it("expanding a server row lists its cached tools with access badges", async () => {
    render(<McpSection />);
    await waitFor(() => screen.getByText("文件检索"));
    // 收起态不显示工具
    expect(screen.queryByTestId("tools-of-srv1")).toBeNull();
    // 点行头展开 → 懒拉工具清单并渲染（字母序）
    fireEvent.click(screen.getByText("文件检索"));
    await waitFor(() => expect(screen.getByTestId("tools-of-srv1")).toBeTruthy());
    expect(screen.getByTestId("tools-of-srv1").className).toMatch(/overflow-y-auto/);
    expect(toolsMock).toHaveBeenCalledWith("srv1");
    expect(screen.getByText("read_file")).toBeTruthy();
    expect(screen.getByText("读文件")).toBeTruthy();
    const badges = screen.getAllByTestId("tool-access-badge");
    expect(badges.length).toBeGreaterThanOrEqual(2);
    expect(badges[0].getAttribute("data-access")).toBe("read");
    // 再点一次收起
    fireEvent.click(screen.getByText("文件检索"));
    await waitFor(() => expect(screen.queryByTestId("tools-of-srv1")).toBeNull());
    // 缓存复用：收起再展开不再发第二次请求
    fireEvent.click(screen.getByText("文件检索"));
    await waitFor(() => expect(screen.getByTestId("tools-of-srv1")).toBeTruthy());
    expect(toolsMock).toHaveBeenCalledTimes(1);
  });

  it("编辑弹窗内测试连接，结果留在弹窗且卡片不展开", async () => {
    render(<McpSection />);
    await waitFor(() => screen.getByText("文件检索"));
    fireEvent.click(screen.getByRole("button", { name: "编辑" }));
    expect(screen.getByRole("button", { name: "测试连接" })).toBeTruthy();
    fireEvent.click(screen.getByRole("button", { name: "测试连接" }));
    await waitFor(() => expect(screen.getByTestId("mcp-form-test-result")).toBeTruthy());
    expect(screen.getByText("测试通过 · 3 工具")).toBeTruthy();
    expect(screen.getByTestId("mcp-form-tools")).toBeTruthy();
    expect(screen.getByTestId("mcp-form-tools").className).not.toMatch(
      /overflow-y-auto/,
    );
    expect(screen.getByText("read_file")).toBeTruthy();
    expect(screen.getByText("读文件")).toBeTruthy();
    expect(screen.queryByTestId("tools-of-srv1")).toBeNull();
    const slot = screen.getByTestId("mcp-card").closest("li");
    expect(slot?.className ?? "").not.toMatch(/col-span/);

    // 改动表单字段后，旧配置的测试结果必须消失，且不能拿未保存的值去测试。
    fireEvent.change(screen.getByDisplayValue("文件检索"), {
      target: { value: "文件检索 2" },
    });
    expect(screen.queryByTestId("mcp-form-test-result")).toBeNull();
    expect(screen.getByTestId("mcp-form-dirty-hint")).toBeTruthy();
    const testBtn = screen.getByRole("button", { name: "测试连接" });
    expect((testBtn as HTMLButtonElement).disabled).toBe(true);
    expect(testMock).toHaveBeenCalledTimes(1);
  });

  it("测试连接失败时在弹窗内给出可诊断错误", async () => {
    testMock.mockRejectedValueOnce(new Error("mcp_unreachable: connect refused"));
    render(<McpSection />);
    await waitFor(() => screen.getByText("文件检索"));
    fireEvent.click(screen.getByRole("button", { name: "编辑" }));
    fireEvent.click(screen.getByRole("button", { name: "测试连接" }));
    await waitFor(() =>
      expect(screen.getByRole("alert").textContent).toContain("工具连不上"),
    );
    expect(screen.queryByTestId("mcp-form-test-result")).toBeNull();
    expect((screen.getByRole("button", { name: "测试连接" }) as HTMLButtonElement).disabled)
      .toBe(false);
  });

  it("接入弹窗不提供测试连接", async () => {
    render(<McpSection />);
    await waitFor(() => screen.getByText("文件检索"));
    fireEvent.click(screen.getByRole("button", { name: "接入" }));
    expect(screen.queryByRole("button", { name: "测试连接" })).toBeNull();
  });
});

describe("SkillSection + ToolCallRecords (light checks)", () => {
  it("invalid skill shows the rejection reason", async () => {
    const { SkillSection } = await import("@/components/agent/SkillSection");
    const invalid: SkillView = {
      id: "bad",
      name: "bad",
      description: "",
      enabled: false,
      valid: false,
      errorCode: "skill_injection",
    };
    skillListMock.mockResolvedValue([invalid]);
    render(<SkillSection />);
    await waitFor(() => expect(screen.getByText("试图改写人格边界，已拦截")).toBeTruthy());
    expect(screen.getByTestId("skill-card")).toBeTruthy();
  });

  it("records card renders outcome dots and details", async () => {
    const { ToolCallRecords } = await import("@/components/agent/ToolCallRecords");
    const rec: ToolCallRecord = {
      id: 1,
      ts: "2026-11-20T10:30:00Z",
      tool: "mcp",
      action: "weather",
      outcome: "ok",
      resultStatus: "auto_allowed",
      paramsSummary: '{"city":"杭州"}',
      promptTrace: "level0:weather | level1:weather | level2:call:weather",
      remote: false,
      durationMs: 42,
    };
    recordsMock.mockResolvedValue([rec]);
    render(<ToolCallRecords />);
    await waitFor(() => expect(screen.getByText("weather")).toBeTruthy());
    fireEvent.click(screen.getByText("weather"));
    expect(screen.getByText(/auto_allowed/)).toBeTruthy();
    expect(screen.getByText(/level0:weather/)).toBeTruthy();
  });
});

describe("PermissionTiersCard + AuditTimeline", () => {
  it("shows tier legend, approval switch, builtin and MCP access rows", async () => {
    const { PermissionTiersCard } = await import("@/components/agent/PermissionTiersCard");
    const { PermissionAccessCatalog } = await import(
      "@/components/agent/PermissionAccessCatalog"
    );
    listMock.mockResolvedValue([{ ...row, enabled: true }]);
    const { Fragment } = await import("react");
    render(
      <Fragment>
        <PermissionTiersCard />
        <PermissionAccessCatalog />
      </Fragment>,
    );
    await waitFor(() => expect(screen.getByTestId("permission-tiers-card")).toBeTruthy());
    expect(screen.getByTestId("access-tier-legend")).toBeTruthy();
    await waitFor(() => expect(builtinMock).toHaveBeenCalled());
    await waitFor(() => expect(screen.getByText("fs_write")).toBeTruthy());
    const askRow = screen.getByText("fs_write").closest("[data-testid=builtin-access-row]");
    expect(askRow?.querySelector('[data-access="ask"]')).toBeTruthy();

    await waitFor(() => expect(screen.getByTestId("mcp-access-list")).toBeTruthy());
    fireEvent.click(screen.getByTestId("mcp-access-server"));
    await waitFor(() => expect(screen.getByTestId("mcp-access-tools-srv1")).toBeTruthy());
    expect(toolsMock).toHaveBeenCalledWith("srv1");
    expect(screen.getByText("list_dir")).toBeTruthy();

    await waitFor(() => expect(approvalGetMock).toHaveBeenCalled());
    fireEvent.click(screen.getByRole("radio", { name: "每次询问" }));
    await waitFor(() => expect(approvalSetMock).toHaveBeenCalledWith("ask"));
    await waitFor(() =>
      expect(screen.getByTestId("approval-mode-hint").textContent).toContain("1 分钟不回应视为拒绝")
    );
  });

  it("full audit timeline filters by outcome and search, shows task id", async () => {
    const { AuditTimeline } = await import("@/components/agent/AuditTimeline");
    const rows: ToolCallRecord[] = [
      {
        id: 1,
        ts: "2026-11-20T10:30:00Z",
        tool: "mcp",
        action: "weather",
        outcome: "ok",
        resultStatus: "auto_allowed",
        paramsSummary: '{"city":"杭州"}',
        remote: false,
        durationMs: 42,
        taskId: "task-1",
      },
      {
        id: 2,
        ts: "2026-11-20T11:00:00Z",
        tool: "builtin",
        action: "fs_write",
        outcome: "denied",
        resultStatus: "denied_by_gate",
        paramsSummary: '{"path":"/tmp/a"}',
        remote: false,
        durationMs: 5,
      },
      {
        id: 3,
        ts: "2026-11-20T11:05:00Z",
        tool: "mcp",
        action: "remote_fetch",
        outcome: "ok",
        resultStatus: "auto_allowed_remote",
        paramsSummary: "{}",
        remote: true,
        durationMs: 120,
      },
    ];
    recordsMock.mockResolvedValue(rows);
    render(<AuditTimeline variant="full" highlightId={1} />);
    await waitFor(() => expect(screen.getByTestId("audit-timeline")).toBeTruthy());
    expect(recordsMock).toHaveBeenCalledWith(200);
    expect(screen.getByTestId("audit-count").textContent).toContain("3 / 3");
    await waitFor(() => expect(screen.getByTestId("audit-task-id")).toBeTruthy());
    expect(screen.getByTestId("audit-task-id").textContent).toContain("task-1");

    fireEvent.change(screen.getByLabelText("按结果筛选"), { target: { value: "denied" } });
    expect(screen.getByTestId("audit-count").textContent).toContain("1 / 3");
    expect(screen.getByText("fs_write")).toBeTruthy();
    expect(screen.queryByText("weather")).toBeNull();

    fireEvent.change(screen.getByLabelText("按结果筛选"), { target: { value: "all" } });
    fireEvent.change(screen.getByLabelText("搜索审计记录"), { target: { value: "remote_fetch" } });
    expect(screen.getByTestId("audit-count").textContent).toContain("1 / 3");
    expect(screen.getByText("remote_fetch")).toBeTruthy();
  });

  it("load more appends older audit pages", async () => {
    const { AuditTimeline } = await import("@/components/agent/AuditTimeline");
    const page1: ToolCallRecord[] = Array.from({ length: 200 }, (_, i) => ({
      id: 300 - i,
      ts: "2026-11-20T10:00:00Z",
      tool: "builtin",
      action: `a${300 - i}`,
      outcome: "ok",
      remote: false,
      durationMs: 1,
    }));
    const page2: ToolCallRecord[] = [
      {
        id: 100,
        ts: "2026-11-19T10:00:00Z",
        tool: "mcp",
        action: "older",
        outcome: "ok",
        remote: false,
        durationMs: 2,
      },
    ];
    recordsMock.mockResolvedValueOnce(page1).mockResolvedValueOnce(page2);
    render(<AuditTimeline variant="full" />);
    await waitFor(() => expect(screen.getByTestId("audit-load-more")).toBeTruthy());
    fireEvent.click(screen.getByTestId("audit-load-more"));
    await waitFor(() => expect(recordsMock).toHaveBeenCalledWith(200, 101));
    await waitFor(() => expect(screen.getByText("older")).toBeTruthy());
  });
});
