// 记忆页样式（memory.css 原值平移）。色板走 Tailwind token，非 token 数值用任意值对齐。

export const memFocus =
  "focus-visible:outline focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-accent-ink";

export const memBadges = "flex flex-wrap gap-1.5";

export const memBadge =
  "inline-flex items-baseline gap-1 whitespace-nowrap rounded-pill border border-solid border-line bg-bg-sunk px-2.5 py-1 text-[12px] leading-[1.45] text-muted no-underline";

export const memBadgeValue = "font-semibold tabular-nums text-ink";

export const memBadgeLink =
  "cursor-pointer transition-[border-color,background,color] duration-[140ms] ease-[ease] hover:border-[color-mix(in_srgb,var(--accent)_35%,transparent)] hover:text-ink " +
  memFocus;

export const memBadgeStatic = "cursor-default";

export const memKinds = "flex flex-wrap items-center gap-1.5";

export const memKindChip =
  "cursor-pointer whitespace-nowrap rounded-[6px] border border-solid px-2 py-[3px] font-[ui-monospace,SFMono-Regular,Menlo,monospace] text-[11px] leading-[1.4] " +
  memFocus;

export const memKindChipOn =
  "border-[color-mix(in_srgb,var(--accent)_40%,transparent)] bg-accent-wash text-accent-ink";

export const memKindChipOff = "border-transparent bg-bg-sunk text-muted hover:text-ink";

export const memToggle =
  "m-0 flex-none cursor-pointer whitespace-nowrap border-0 [background:none] px-0 py-0.5 font-[inherit] text-[11px] font-normal leading-[1.4] text-accent-ink " +
  memFocus;

export const memRow =
  "flex flex-col gap-0.5 py-2 [border-top:1px_solid_rgba(60,50,30,0.06)] first-of-type:border-t-0";

export const memRowDerived = "pl-2 [border-left:1px_dashed_var(--line)]";

export const memRowMain = "flex min-w-0 items-baseline gap-2.5";

export const memText = "min-w-0 flex-1 text-[13px] leading-[1.5] [overflow-wrap:anywhere]";

export const memTs =
  "flex-none whitespace-nowrap text-[11px] leading-[1.4] tabular-nums";

export const memRowMeta = "flex min-w-0 items-baseline gap-2";

export const memKind =
  "max-w-full flex-none truncate font-[ui-monospace,SFMono-Regular,Menlo,monospace] text-[11px] leading-[1.4] text-muted";

export const memEmpty = "mx-0 my-1 text-[12px] leading-[1.55] text-muted";

export const memEventScroll =
  "max-h-[280px] overflow-auto overscroll-contain pr-0.5 max-[560px]:max-h-[220px]";

export const memGroups = "gap-2.5";

export const memGroup =
  "pt-2.5 [border-top:1px_solid_rgba(60,50,30,0.06)] first-of-type:border-t-0 first-of-type:pt-0 [&:not([open])>summary]:after:-rotate-90";

export const memSummary =
  "flex cursor-pointer list-none items-baseline justify-between gap-2 [&::-webkit-details-marker]:hidden after:flex-none after:text-[10px] after:text-muted after:content-['▾'] after:[transition:transform_160ms_ease]";

export const memSecondaryTools = [
  "flex flex-col gap-2",
  "[&_.tools]:grid-cols-2 [&_.tools]:gap-1.5",
  "max-[560px]:[&_.tools]:grid-cols-1",
  "[&_.tool]:rounded-sm [&_.tool]:bg-bg-sunk [&_.tool]:px-2 [&_.tool]:py-[7px] [&_.tool]:shadow-none",
  "[&_.tool:hover:not(:disabled)]:transform-none [&_.tool:hover:not(:disabled)]:shadow-none",
  "[&_.tool-name]:text-[12px]",
  "[&_.tool-sub]:whitespace-normal [&_.tool-sub]:text-[11px]",
].join(" ");

export const memSecondaryLabel = "m-0 text-[11px] leading-[1.4] text-muted";

export const memActionsSticky =
  "sticky bottom-0 z-[2] m-0 border-t border-solid border-line-soft bg-[color-mix(in_srgb,var(--card)_94%,transparent)] backdrop-blur";

export const memActions = "flex flex-wrap items-center gap-2 p-0";

export const memHint = "w-full text-[11px] leading-[1.55] text-muted";
