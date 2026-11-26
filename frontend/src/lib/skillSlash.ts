// Composer `/` skill pin helpers（plan-skill-slash）。纯函数，便于 vitest。

/** 与 Rust `ENGINE_PACK_IDS` 对齐：不进 slash 菜单。 */
export const ENGINE_SKILL_IDS = new Set(["daily-summary", "weekly-summary"]);

/** 与 `SIMULTANEOUS_SKILLS` 对齐。 */
export const MAX_PINNED_SKILLS = 2;

export type SkillPick = {
  id: string;
  name: string;
  description: string;
};

export type SlashQuery = {
  /** `/` 在 value 中的下标 */
  start: number;
  query: string;
};

/** 光标前是否构成「空白或行首 + /query」触发。 */
export function detectSlashQuery(value: string, cursor: number): SlashQuery | null {
  const before = value.slice(0, Math.max(0, Math.min(cursor, value.length)));
  const m = before.match(/(?:^|[\s])\/([a-z0-9-]*)$/i);
  if (!m) return null;
  const query = m[1] ?? "";
  const start = before.length - query.length - 1;
  return { start, query };
}

/** 选中后去掉当前 `/query` 片段，光标落到 start。 */
export function stripSlashQuery(
  value: string,
  slash: SlashQuery
): { value: string; cursor: number } {
  const end = slash.start + 1 + slash.query.length;
  const next = value.slice(0, slash.start) + value.slice(end);
  return { value: next, cursor: slash.start };
}

export function filterSkills(skills: SkillPick[], query: string): SkillPick[] {
  const q = query.trim().toLowerCase();
  if (!q) return skills;
  return skills.filter(
    (s) =>
      s.id.toLowerCase().includes(q) ||
      s.name.toLowerCase().includes(q) ||
      s.description.toLowerCase().includes(q)
  );
}

/** skill_list → slash 候选：valid、非 engine。 */
export function toSlashCandidates(
  rows: {
    id: string;
    name: string;
    description: string;
    valid: boolean;
  }[]
): SkillPick[] {
  return rows
    .filter((r) => r.valid && !ENGINE_SKILL_IDS.has(r.id))
    .map((r) => ({
      id: r.id,
      name: r.name,
      description: r.description,
    }));
}
