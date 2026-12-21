// 设置分区元数据（plan-settings-split v1）：groups → section → tabs。
// 纯函数，无 React 依赖，单测直接覆盖。

export type SettingsSectionId =
  | "presence"
  | "persona"
  | "memory"
  | "model"
  | "skill"
  | "mcp"
  | "policy"
  | "connectors"
  | "sense"
  | "audit"
  | "appearance"
  | "data"
  | "runtime"
  | "diagnostics"
  | "about";

/** @deprecated 兼容旧深链；解析后落到新 id */
export type LegacySettingsSectionId = "access" | "ops" | "agent";

export type CapabilityKind = "mcp" | "skill";

export interface SettingsTabDef {
  id: string;
  label: string;
  /** 页头「了解这个分区」展开后的说明；缺省用 section.blurb */
  blurb?: string;
}

export interface SettingsSectionDef {
  id: SettingsSectionId;
  label: string;
  group: string;
  blurb: string;
  tabs: SettingsTabDef[];
}

/** 索引 / 左栏顺序 = 展示顺序。 */
export const SETTINGS_SECTIONS: SettingsSectionDef[] = [
  {
    id: "presence",
    label: "形象",
    group: "我与它",
    blurb: "舞台、称呼与主动频率；皮肤另页。",
    tabs: [
      { id: "look", label: "形象" },
      { id: "skin", label: "皮肤" },
    ],
  },
  {
    id: "persona",
    label: "人格",
    group: "我与它",
    blurb: "它是谁、跟你熟到哪、能帮到哪。",
    tabs: [
      { id: "rules", label: "人格" },
      { id: "bond", label: "关系与能力" },
      { id: "portrait", label: "画像" },
    ],
  },
  {
    id: "memory",
    label: "记忆",
    group: "我与它",
    blurb: "只读查看；可整理，不可偷偷改写。",
    tabs: [
      { id: "browse", label: "浏览" },
      { id: "maintain", label: "整理" },
    ],
  },
  {
    id: "model",
    label: "模型",
    group: "智能",
    blurb: "本地、下载目录与云端 opt-in。",
    tabs: [
      { id: "local", label: "本地" },
      { id: "pull", label: "下载" },
      { id: "cloud", label: "云端" },
    ],
  },
  {
    id: "skill",
    label: "Skill",
    group: "智能",
    blurb: "本机技能、市场与待处理。",
    tabs: [
      { id: "all", label: "全部", blurb: "本机已装技能，含启用与停用。" },
      { id: "enabled", label: "已启用", blurb: "已打开的技能。云端对话会注入名称与简介。" },
      { id: "installed", label: "已安装", blurb: "已装但未启用的技能，含拒载。" },
      { id: "market", label: "skills 市场", blurb: "策展目录里还没装的 Skill。安装后默认停用。" },
      { id: "inbox", label: "待处理", blurb: "自动提取与待审阅草稿。预览后再启用。" },
    ],
  },
  {
    id: "mcp",
    label: "MCP",
    group: "智能",
    blurb: "本机 MCP、市场与日志。",
    tabs: [
      { id: "all", label: "全部", blurb: "本机已接入的 MCP，含启用与停用。" },
      { id: "enabled", label: "已启用", blurb: "已打开的 MCP。云端对话可调用其工具。" },
      { id: "installed", label: "已安装", blurb: "已接入但未启用的 MCP。" },
      { id: "market", label: "mcp 市场", blurb: "策展目录里还没装的 MCP。安装后默认停用。" },
      { id: "logs", label: "日志", blurb: "启停、测试与调用留下的运行日志。" },
    ],
  },
  {
    id: "policy",
    label: "工具策略",
    group: "权限与安全",
    blurb: "档位预设、Ask 与预算。",
    tabs: [
      { id: "tiers", label: "档位" },
      { id: "ask", label: "Ask 与预算" },
    ],
  },
  {
    id: "connectors",
    label: "连接器",
    group: "权限与安全",
    blurb: "日历 / 邮件 / 文件 / 网页；关则只留开关。",
    tabs: [
      { id: "calendar", label: "日历" },
      { id: "mail", label: "邮件" },
      { id: "files", label: "文件" },
      { id: "web", label: "网页" },
    ],
  },
  {
    id: "sense",
    label: "感知与边界",
    group: "权限与安全",
    blurb: "感知范围、对话边界与计划进度。",
    tabs: [
      { id: "perception", label: "感知" },
      { id: "boundary", label: "边界" },
      { id: "plan", label: "计划" },
    ],
  },
  {
    id: "audit",
    label: "工具审计",
    group: "权限与安全",
    blurb: "工具调用时间线。",
    tabs: [{ id: "timeline", label: "时间线" }],
  },
  {
    id: "appearance",
    label: "外观",
    group: "系统",
    blurb: "主题色；表情预览默认折叠。",
    tabs: [{ id: "theme", label: "主题" }],
  },
  {
    id: "data",
    label: "数据",
    group: "系统",
    blurb: "导出 / 导入与可携带。",
    tabs: [{ id: "portability", label: "可携带" }],
  },
  {
    id: "runtime",
    label: "运行",
    group: "系统",
    blurb: "后台作业与循环。",
    tabs: [
      { id: "jobs", label: "作业" },
      { id: "loops", label: "循环" },
    ],
  },
  {
    id: "diagnostics",
    label: "诊断",
    group: "系统",
    blurb: "观测、会话统计与日志。",
    tabs: [
      { id: "status", label: "状态" },
      { id: "logs", label: "日志" },
    ],
  },
  {
    id: "about",
    label: "关于",
    group: "系统",
    blurb: "版本与检查更新。",
    tabs: [{ id: "update", label: "更新" }],
  },
];

const BY_ID = new Map(SETTINGS_SECTIONS.map((s) => [s.id, s] as const));

/** 旧 section id → 新 section（+ 默认 tab 由 resolve 补）。 */
export const LEGACY_SECTION_MAP: Record<string, SettingsSectionId> = {
  access: "policy",
  ops: "about",
};

/** 旧平级路由 → 设置分区（redirect 用）。 */
export const LEGACY_PATH_TO_SECTION: Record<string, SettingsSectionId> = {
  "/face": "presence",
  "/tools": "policy",
  "/memory": "memory",
};

export const DEFAULT_SETTINGS_SECTION: SettingsSectionId = "presence";

export function sectionById(id: string | null | undefined): SettingsSectionDef | null {
  if (!id) return null;
  const mapped = LEGACY_SECTION_MAP[id] ?? id;
  return BY_ID.get(mapped as SettingsSectionId) ?? null;
}

export function defaultTabFor(section: SettingsSectionDef): string {
  return section.tabs[0]?.id ?? "look";
}

export function settingsTabBlurb(
  section: SettingsSectionDef,
  tabId: string
): string {
  return section.tabs.find((t) => t.id === tabId)?.blurb ?? section.blurb;
}

/** highlight 落到能看见该技能的 Skill tab。 */
export function skillTabForHighlight(skill: {
  enabled: boolean;
  autoExtracted?: boolean | null;
}): "inbox" | "enabled" | "installed" {
  if (skill.autoExtracted && !skill.enabled) return "inbox";
  if (skill.enabled) return "enabled";
  return "installed";
}

/** highlight 落到能看见该 MCP 的 tab。 */
export function mcpTabForHighlight(server: {
  enabled: boolean;
}): "enabled" | "installed" {
  return server.enabled ? "enabled" : "installed";
}

export function resolveSettingsTab(
  section: SettingsSectionDef,
  tab: string | null | undefined
): string {
  if (tab && section.tabs.some((t) => t.id === tab)) return tab;
  return defaultTabFor(section);
}

export function settingsHref(
  section?: SettingsSectionId,
  tab?: string
): string {
  if (!section) return "/settings";
  const def = BY_ID.get(section);
  const q = new URLSearchParams();
  q.set("section", section);
  const t = tab ?? (def ? defaultTabFor(def) : undefined);
  if (t) q.set("tab", t);
  return `/settings?${q.toString()}`;
}

/** MCP / Skill 深链；catalog → tab=market。 */
export function settingsCapabilityHref(
  kind: CapabilityKind,
  opts?: { highlight?: string; catalog?: boolean; tab?: string }
): string {
  const q = new URLSearchParams();
  q.set("section", kind);
  const tab =
    opts?.tab ?? (opts?.catalog ? "market" : defaultTabFor(BY_ID.get(kind)!));
  q.set("tab", tab);
  if (opts?.highlight) q.set("highlight", opts.highlight);
  return `/settings?${q.toString()}`;
}

/**
 * 旧 `section=agent&tab=*` → 新分区 URL。
 * 无 tab 默认 mcp/all；catalog → mcp&tab=market。
 */
export function resolveAgentLegacyHref(
  section: string | null | undefined,
  tab: string | null | undefined,
  highlight: string | null | undefined
): string | null {
  if (section !== "agent") return null;
  if (tab === "skill") {
    return settingsCapabilityHref("skill", {
      highlight: highlight || undefined,
    });
  }
  if (tab === "catalog") {
    return settingsCapabilityHref("mcp", {
      highlight: highlight || undefined,
      catalog: true,
    });
  }
  return settingsCapabilityHref("mcp", {
    highlight: highlight || undefined,
  });
}

/** 审计完整页；可选高亮某一行 id。 */
export function settingsAuditHref(highlightId?: number): string {
  const base = settingsHref("audit", "timeline");
  return highlightId != null ? `${base}&highlight=${highlightId}` : base;
}

/** 解析 query：兼容旧 access/ops、catalog=1。 */
export function resolveSettingsLocation(input: {
  section: string | null | undefined;
  tab: string | null | undefined;
  catalog?: boolean;
}): { sectionId: SettingsSectionId; tabId: string; replaced: boolean } {
  const raw = input.section;
  let replaced = false;

  if (!raw) {
    const def = BY_ID.get(DEFAULT_SETTINGS_SECTION)!;
    return {
      sectionId: DEFAULT_SETTINGS_SECTION,
      tabId: defaultTabFor(def),
      replaced: true,
    };
  }

  let sectionId = (LEGACY_SECTION_MAP[raw] ?? raw) as string;
  if (LEGACY_SECTION_MAP[raw]) replaced = true;

  const def = BY_ID.get(sectionId as SettingsSectionId);
  if (!def) {
    const fallback = BY_ID.get(DEFAULT_SETTINGS_SECTION)!;
    return {
      sectionId: DEFAULT_SETTINGS_SECTION,
      tabId: defaultTabFor(fallback),
      replaced: true,
    };
  }

  let tabId = resolveSettingsTab(def, input.tab);
  if (
    (def.id === "skill" || def.id === "mcp") &&
    (input.catalog || input.tab === "catalog")
  ) {
    tabId = "market";
    replaced = true;
  }
  if (!input.tab || input.tab !== tabId) {
    // 缺省 tab 或非法 tab → 规范化
    if (!input.tab || !def.tabs.some((t) => t.id === input.tab)) {
      replaced = true;
    }
  }

  return { sectionId: def.id, tabId, replaced };
}

/** 按 group 聚合，保 SETTINGS_SECTIONS 顺序。 */
export function settingsGroups(): {
  group: string;
  items: SettingsSectionDef[];
}[] {
  const out: { group: string; items: SettingsSectionDef[] }[] = [];
  for (const s of SETTINGS_SECTIONS) {
    const last = out[out.length - 1];
    if (last && last.group === s.group) last.items.push(s);
    else out.push({ group: s.group, items: [s] });
  }
  return out;
}
