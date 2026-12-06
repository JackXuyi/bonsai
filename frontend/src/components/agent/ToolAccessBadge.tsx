// 权限档徽标：只读 / 询问 / 禁止（roadmap G-10）。
// 有意不用 ui/Badge：档位要无描边胶囊色块；Badge tag 是描边标签，语义不同。
import {
  TOOL_ACCESS_HINT,
  TOOL_ACCESS_LABEL,
  normalizeToolAccess,
  type ToolAccess,
} from "@/lib/toolAccess";

export interface ToolAccessBadgeProps {
  access?: string | null;
  /** 紧凑：只显示标签，不写 title 外的提示。 */
  compact?: boolean;
}

export function ToolAccessBadge({ access, compact }: ToolAccessBadgeProps) {
  const tier: ToolAccess = normalizeToolAccess(access);
  return (
    <span
      className="flex-none whitespace-nowrap rounded-pill bg-[color-mix(in_srgb,var(--ok)_16%,transparent)] px-1.5 py-px text-[10px] leading-none text-accent-ink data-[access=ask]:bg-[color-mix(in_srgb,var(--warn)_16%,transparent)] data-[access=ask]:text-warn data-[access=forbidden]:bg-[color-mix(in_srgb,var(--danger)_14%,transparent)] data-[access=forbidden]:text-danger"
      data-access={tier}
      data-testid="tool-access-badge"
      title={TOOL_ACCESS_HINT[tier]}
    >
      {TOOL_ACCESS_LABEL[tier]}
      {!compact && <span className="sr-only">：{TOOL_ACCESS_HINT[tier]}</span>}
    </span>
  );
}
