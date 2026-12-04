/** 能力卡里多处共用的 Tailwind 串（原 globals.css `.agent-*`）。 */

export const approvalRow = "mb-0.5 mt-2.5 flex flex-wrap items-center gap-2";

/** 说明挤到下一整行。 */
export const approvalNote = "m-0 flex-[1_1_100%]";

/**
 * 传输胶囊。stdio 默认 ok，http 走 warn。
 * builtin 没有 info token，沿用原来的蓝。
 */
export const transportBadge =
  "flex-none whitespace-nowrap rounded-pill bg-[color-mix(in_srgb,var(--ok)_16%,transparent)] px-1.5 py-px text-[10px] leading-none text-accent-ink data-[transport=http]:bg-[color-mix(in_srgb,var(--warn)_16%,transparent)] data-[transport=http]:text-warn data-[transport=builtin]:bg-[rgba(55,138,221,0.14)] data-[transport=builtin]:text-[#185fa5]";

export const remoteBadge =
  "flex-none whitespace-nowrap rounded-pill bg-[color-mix(in_srgb,var(--warn)_16%,transparent)] px-1.5 py-px text-[10px] leading-none text-warn";

export const auditLink = "text-accent underline underline-offset-2";
