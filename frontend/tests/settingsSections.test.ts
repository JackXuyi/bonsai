import { describe, expect, it } from "vitest";
import {
  LEGACY_PATH_TO_SECTION,
  LEGACY_SECTION_MAP,
  SETTINGS_SECTIONS,
  resolveAgentLegacyHref,
  resolveSettingsLocation,
  sectionById,
  settingsAuditHref,
  settingsCapabilityHref,
  settingsGroups,
  settingsHref,
  mcpTabForHighlight,
  skillTabForHighlight,
} from "@/lib/settingsSections";

describe("settingsSections", () => {
  it("十四二级四组且含 tabs", () => {
    expect(SETTINGS_SECTIONS.map((s) => s.id)).toEqual([
      "presence",
      "persona",
      "memory",
      "model",
      "skill",
      "mcp",
      "policy",
      "connectors",
      "sense",
      "audit",
      "appearance",
      "data",
      "runtime",
      "diagnostics",
      "about",
    ]);
    const groups = settingsGroups();
    expect(groups.map((g) => g.group)).toEqual([
      "我与它",
      "智能",
      "权限与安全",
      "系统",
    ]);
    expect(groups[2].items.map((i) => i.id)).toEqual([
      "policy",
      "connectors",
      "sense",
      "audit",
    ]);
    expect(sectionById("presence")?.tabs.map((t) => t.id)).toEqual([
      "look",
      "skin",
    ]);
    expect(sectionById("skill")?.tabs.map((t) => t.label)).toEqual([
      "全部",
      "已启用",
      "已安装",
      "skills 市场",
      "待处理",
    ]);
    expect(skillTabForHighlight({ enabled: true })).toBe("enabled");
    expect(skillTabForHighlight({ enabled: false })).toBe("installed");
    expect(
      skillTabForHighlight({ enabled: false, autoExtracted: true })
    ).toBe("inbox");
    expect(sectionById("mcp")?.tabs.map((t) => t.label)).toEqual([
      "全部",
      "已启用",
      "已安装",
      "mcp 市场",
      "日志",
    ]);
    expect(mcpTabForHighlight({ enabled: true })).toBe("enabled");
    expect(mcpTabForHighlight({ enabled: false })).toBe("installed");
  });

  it("旧路由映射与 href / sectionById", () => {
    expect(LEGACY_PATH_TO_SECTION["/face"]).toBe("presence");
    expect(LEGACY_PATH_TO_SECTION["/tools"]).toBe("policy");
    expect(LEGACY_PATH_TO_SECTION["/memory"]).toBe("memory");
    expect(LEGACY_SECTION_MAP.access).toBe("policy");
    expect(LEGACY_SECTION_MAP.ops).toBe("about");
    expect(settingsHref()).toBe("/settings");
    expect(settingsHref("model")).toBe("/settings?section=model&tab=local");
    expect(settingsHref("skill")).toBe("/settings?section=skill&tab=all");
    expect(settingsHref("mcp")).toBe("/settings?section=mcp&tab=all");
    expect(settingsHref("mcp", "catalog")).toBe(
      "/settings?section=mcp&tab=catalog"
    );
    expect(settingsHref("audit")).toBe(
      "/settings?section=audit&tab=timeline"
    );
    expect(settingsAuditHref()).toBe(
      "/settings?section=audit&tab=timeline"
    );
    expect(settingsAuditHref(42)).toBe(
      "/settings?section=audit&tab=timeline&highlight=42"
    );
    expect(sectionById("memory")?.label).toBe("记忆");
    expect(sectionById("access")?.id).toBe("policy");
    expect(sectionById("ops")?.id).toBe("about");
    expect(sectionById("agent")).toBeNull();
    expect(sectionById("nope")).toBeNull();
    expect(sectionById(null)).toBeNull();
  });

  it("capability href 与 agent legacy 映射", () => {
    expect(settingsCapabilityHref("mcp")).toBe(
      "/settings?section=mcp&tab=all"
    );
    expect(settingsCapabilityHref("skill", { highlight: "s1" })).toBe(
      "/settings?section=skill&tab=all&highlight=s1"
    );
    expect(settingsCapabilityHref("skill", { catalog: true })).toBe(
      "/settings?section=skill&tab=market"
    );
    expect(settingsCapabilityHref("mcp", { catalog: true })).toBe(
      "/settings?section=mcp&tab=market"
    );
    expect(resolveAgentLegacyHref("agent", null, null)).toBe(
      "/settings?section=mcp&tab=all"
    );
    expect(resolveAgentLegacyHref("agent", "mcp", "x")).toBe(
      "/settings?section=mcp&tab=all&highlight=x"
    );
    expect(resolveAgentLegacyHref("agent", "skill", null)).toBe(
      "/settings?section=skill&tab=all"
    );
    expect(resolveAgentLegacyHref("agent", "catalog", "y")).toBe(
      "/settings?section=mcp&tab=market&highlight=y"
    );
    expect(resolveAgentLegacyHref("model", "mcp", null)).toBeNull();
  });

  it("resolveSettingsLocation 默认与兼容", () => {
    expect(resolveSettingsLocation({ section: null, tab: null })).toEqual({
      sectionId: "presence",
      tabId: "look",
      replaced: true,
    });
    expect(
      resolveSettingsLocation({ section: "access", tab: null })
    ).toMatchObject({
      sectionId: "policy",
      tabId: "tiers",
      replaced: true,
    });
    expect(
      resolveSettingsLocation({
        section: "mcp",
        tab: "installed",
        catalog: true,
      })
    ).toMatchObject({
      sectionId: "mcp",
      tabId: "market",
      replaced: true,
    });
    expect(resolveSettingsLocation({ section: "mcp", tab: null })).toEqual({
      sectionId: "mcp",
      tabId: "all",
      replaced: true,
    });
    expect(
      resolveSettingsLocation({ section: "mcp", tab: "catalog" })
    ).toEqual({
      sectionId: "mcp",
      tabId: "market",
      replaced: true,
    });
    expect(
      resolveSettingsLocation({ section: "persona", tab: "bond" })
    ).toEqual({
      sectionId: "persona",
      tabId: "bond",
      replaced: false,
    });
    expect(resolveSettingsLocation({ section: "skill", tab: null })).toEqual({
      sectionId: "skill",
      tabId: "all",
      replaced: true,
    });
    expect(
      resolveSettingsLocation({ section: "skill", tab: "catalog" })
    ).toEqual({
      sectionId: "skill",
      tabId: "market",
      replaced: true,
    });
    expect(
      resolveSettingsLocation({
        section: "skill",
        tab: "installed",
        catalog: true,
      })
    ).toMatchObject({
      sectionId: "skill",
      tabId: "market",
      replaced: true,
    });
  });
});
