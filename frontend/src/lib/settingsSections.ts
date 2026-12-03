// 设置分区元数据（plan-chat-first-ui v2 + plan-capability-market v2）。
// 纯函数，无 React 依赖，单测直接覆盖。

export type SettingsSectionId =
  | "presence"
  | "persona"
  | "memory"
  | "model"
  | "mcp"
  | "skill"
  | "access"
  | "audit"
  | "ops";

export type CapabilityKind = "mcp" | "skill";

export interface SettingsSectionDef {
  id: SettingsSectionId;
  label: string;
  /** 索引页分组标题 */
  group: string;
  /** 一行职责说明：索引与详情页共用 */
  blurb: string;
}

/** 索引顺序 = 展示顺序（组内按数组序）。 */
export const SETTINGS_SECTIONS: SettingsSectionDef[] = [
  {
    id: "presence",
    label: "形象",
    group: "我与它",
    blurb: "称呼、皮肤、主题与主动频率，决定它在桌面上的样子与打扰度。",
  },
  {
    id: "persona",
    label: "人格与关系",
    group: "我与它",
    blurb: "人格轮廓、关系成长与能力边界。",
  },
  {
    id: "memory",
    label: "记忆",
    group: "我与它",
    blurb: "只读查看它记住的事；可整理，不可偷偷改写。",
  },
  {
    id: "model",
    label: "模型",
    group: "智能",
    blurb: "本地与云端模型、路由与下载状态。",
  },
  {
    id: "mcp",
    label: "MCP",
    group: "智能",
    blurb: "接入、扫描、启用与测试本机 MCP。",
  },
  {
    id: "skill",
    label: "Skill",
    group: "智能",
    blurb: "添加、提取、启用与编辑本机 Skill。",
  },
  {
    id: "access",
    label: "权限与工具",
    group: "系统",
    blurb: "三档权限说明、Ask 策略、日历 / 邮件 / 文件与感知范围。",
  },
  {
    id: "audit",
    label: "工具审计",
    group: "系统",
    blurb: "全部工具调用时间线：参数摘要、结果状态与任务关联。",
  },
  {
    id: "ops",
    label: "运维",
    group: "系统",
    blurb: "数据可携带、后台作业、循环、诊断与日志。",
  },
];

const BY_ID = new Map(SETTINGS_SECTIONS.map((s) => [s.id, s] as const));

/** 旧平级路由 → 设置分区（redirect 用）。 */
export const LEGACY_PATH_TO_SECTION: Record<string, SettingsSectionId> = {
  "/face": "presence",
  "/tools": "access",
  "/memory": "memory",
};

export function sectionById(id: string | null | undefined): SettingsSectionDef | null {
  if (!id) return null;
  return BY_ID.get(id as SettingsSectionId) ?? null;
}

export function settingsHref(section?: SettingsSectionId): string {
  return section ? `/settings?section=${section}` : "/settings";
}

/** MCP / Skill 深链；可选 highlight 与展开目录。 */
export function settingsCapabilityHref(
  kind: CapabilityKind,
  opts?: { highlight?: string; catalog?: boolean }
): string {
  const q = new URLSearchParams();
  q.set("section", kind);
  if (opts?.highlight) q.set("highlight", opts.highlight);
  if (opts?.catalog) q.set("catalog", "1");
  return `/settings?${q.toString()}`;
}

/**
 * 旧 `section=agent&tab=*` → 新分区 URL（plan-capability-market v2）。
 * 无 tab 默认 mcp；catalog → mcp&catalog=1。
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
  // tab=mcp 或缺失 → mcp
  return settingsCapabilityHref("mcp", {
    highlight: highlight || undefined,
  });
}

/** 审计完整页；可选高亮某一行 id。 */
export function settingsAuditHref(highlightId?: number): string {
  const base = settingsHref("audit");
  return highlightId != null ? `${base}&highlight=${highlightId}` : base;
}

/** 按 group 聚合，保 SETTINGS_SECTIONS 顺序。 */
export function settingsGroups(): { group: string; items: SettingsSectionDef[] }[] {
  const out: { group: string; items: SettingsSectionDef[] }[] = [];
  for (const s of SETTINGS_SECTIONS) {
    const last = out[out.length - 1];
    if (last && last.group === s.group) last.items.push(s);
    else out.push({ group: s.group, items: [s] });
  }
  return out;
}
