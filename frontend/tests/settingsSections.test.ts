import { describe, expect, it } from "vitest";
import {
  LEGACY_PATH_TO_SECTION,
  SETTINGS_SECTIONS,
  resolveAgentLegacyHref,
  sectionById,
  settingsAuditHref,
  settingsCapabilityHref,
  settingsGroups,
  settingsHref,
} from "@/lib/settingsSections";

describe("settingsSections", () => {
  it("九分区齐全且智能组含 MCP/Skill", () => {
    expect(SETTINGS_SECTIONS.map((s) => s.id)).toEqual([
      "presence",
      "persona",
      "memory",
      "model",
      "mcp",
      "skill",
      "access",
      "audit",
      "ops",
    ]);
    const groups = settingsGroups();
    expect(groups.map((g) => g.group)).toEqual(["我与它", "智能", "系统"]);
    expect(groups[1].items.map((i) => i.id)).toEqual(["model", "mcp", "skill"]);
    expect(groups[2].items.map((i) => i.id)).toEqual(["access", "audit", "ops"]);
  });

  it("旧路由映射与 href / sectionById", () => {
    expect(LEGACY_PATH_TO_SECTION["/face"]).toBe("presence");
    expect(LEGACY_PATH_TO_SECTION["/tools"]).toBe("access");
    expect(LEGACY_PATH_TO_SECTION["/memory"]).toBe("memory");
    expect(settingsHref()).toBe("/settings");
    expect(settingsHref("model")).toBe("/settings?section=model");
    expect(settingsHref("mcp")).toBe("/settings?section=mcp");
    expect(settingsHref("skill")).toBe("/settings?section=skill");
    expect(settingsHref("audit")).toBe("/settings?section=audit");
    expect(settingsAuditHref()).toBe("/settings?section=audit");
    expect(settingsAuditHref(42)).toBe("/settings?section=audit&highlight=42");
    expect(sectionById("memory")?.label).toBe("记忆");
    expect(sectionById("mcp")?.label).toBe("MCP");
    expect(sectionById("agent")).toBeNull();
    expect(sectionById("nope")).toBeNull();
    expect(sectionById(null)).toBeNull();
  });

  it("capability href 与 agent legacy 映射", () => {
    expect(settingsCapabilityHref("mcp")).toBe("/settings?section=mcp");
    expect(settingsCapabilityHref("skill", { highlight: "s1" })).toBe(
      "/settings?section=skill&highlight=s1"
    );
    expect(settingsCapabilityHref("mcp", { catalog: true })).toBe(
      "/settings?section=mcp&catalog=1"
    );
    expect(resolveAgentLegacyHref("agent", null, null)).toBe(
      "/settings?section=mcp"
    );
    expect(resolveAgentLegacyHref("agent", "mcp", "x")).toBe(
      "/settings?section=mcp&highlight=x"
    );
    expect(resolveAgentLegacyHref("agent", "skill", null)).toBe(
      "/settings?section=skill"
    );
    expect(resolveAgentLegacyHref("agent", "catalog", "y")).toBe(
      "/settings?section=mcp&highlight=y&catalog=1"
    );
    expect(resolveAgentLegacyHref("model", "mcp", null)).toBeNull();
  });
});
