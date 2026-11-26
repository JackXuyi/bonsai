"use client";

// Composer `/` skill 菜单（plan-skill-slash）。
import type { SkillPick } from "@/lib/skillSlash";

export type SkillSlashMenuProps = {
  items: SkillPick[];
  activeIndex: number;
  onHover: (index: number) => void;
  onPick: (skill: SkillPick) => void;
  /** 已满 2 个时整表禁用说明 */
  capped: boolean;
};

export function SkillSlashMenu({
  items,
  activeIndex,
  onHover,
  onPick,
  capped,
}: SkillSlashMenuProps) {
  if (items.length === 0) {
    return (
      <div className="skill-slash-menu" role="listbox" aria-label="技能">
        <div className="skill-slash-empty">没有匹配的技能</div>
      </div>
    );
  }

  return (
    <div className="skill-slash-menu" role="listbox" aria-label="技能">
      {capped ? (
        <div className="skill-slash-empty">本轮最多 2 个技能</div>
      ) : null}
      {items.map((s, i) => {
        const active = i === activeIndex;
        return (
          <button
            key={s.id}
            type="button"
            role="option"
            aria-selected={active}
            className={`skill-slash-item${active ? " active" : ""}`}
            disabled={capped}
            onMouseEnter={() => onHover(i)}
            onClick={() => onPick(s)}
          >
            <span className="skill-slash-name">{s.name}</span>
            <span className="skill-slash-id">/{s.id}</span>
            {s.description ? (
              <span className="skill-slash-desc">{s.description}</span>
            ) : null}
          </button>
        );
      })}
    </div>
  );
}
