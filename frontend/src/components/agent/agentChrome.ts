/** 能力卡里多处共用的 Tailwind 串（原 globals.css `.agent-*`）。 */

export const approvalRow = "mb-0.5 mt-2.5 flex flex-wrap items-center gap-2";

/** 说明挤到下一整行。 */
export const approvalNote = "m-0 flex-[1_1_100%]";

/**
 * 传输徽章（对齐 antd Tag：4px 圆角描边，非胶囊）。
 * stdio 默认 ok，http 走 warn；builtin 没有 info token，沿用原来的蓝。
 */
export const transportBadge =
  "inline-flex flex-none items-center h-[22px] whitespace-nowrap rounded-[4px] border border-solid border-[color-mix(in_srgb,var(--ok)_30%,var(--line))] bg-[color-mix(in_srgb,var(--ok)_12%,transparent)] px-2 text-xs leading-none text-accent-ink data-[transport=http]:border-[color-mix(in_srgb,var(--warn)_35%,var(--line))] data-[transport=http]:bg-[color-mix(in_srgb,var(--warn)_12%,transparent)] data-[transport=http]:text-warn data-[transport=builtin]:border-[color-mix(in_srgb,#378add_35%,var(--line))] data-[transport=builtin]:bg-[rgba(55,138,221,0.14)] data-[transport=builtin]:text-[#185fa5]";

export const remoteBadge =
  "inline-flex flex-none items-center h-[22px] whitespace-nowrap rounded-[4px] border border-solid border-[color-mix(in_srgb,var(--warn)_35%,var(--line))] bg-[color-mix(in_srgb,var(--warn)_12%,transparent)] px-2 text-xs leading-none text-warn";

export const auditLink = "text-accent underline underline-offset-2";
