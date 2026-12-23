// Composer / slash / 产物条 / 授权条 / 统计条（composer.css 布局段平移）。
// chat-pet 尺寸覆盖在 chatPet 父级选择器；ink 阴影用 theme-ink 变体。
import { cn } from "@/lib/cn";

export const composerDock =
  "composer-dock flex-none px-s4 pb-[max(var(--space-4),env(safe-area-inset-bottom))] pt-s2 min-[900px]:px-s5";

export const composerCol =
  "mx-auto flex w-full max-w-reading flex-col gap-2";

export const composerStage = "relative flex-none";

/** 坞：静默玻璃感；审批时降实体；滚动收缩；发送瞬间高光脉冲。 */
export function composerForm(opts?: {
  compact?: boolean;
  pulse?: boolean;
  solid?: boolean;
}): string {
  const compact = Boolean(opts?.compact);
  const pulse = Boolean(opts?.pulse);
  const solid = Boolean(opts?.solid);
  return cn(
    "composer relative flex flex-none flex-col items-stretch gap-1.5 border border-solid border-line px-2.5 pb-2 pl-[14px] pt-2.5",
    "transition-[border-color,box-shadow,border-radius,padding,background] duration-[480ms] ease-[cubic-bezier(0.23,1,0.32,1)]",
    "focus-within:border-accent focus-within:shadow-[var(--focus-ring),0_10px_28px_color-mix(in_srgb,var(--ink)_6%,transparent)]",
    "motion-reduce:transition-none theme-ink:shadow-[0_2px_14px_rgba(0,0,0,0.32)]",
    compact ? "rounded-[14px] pt-2 pb-1.5" : "rounded-[18px]",
    solid
      ? "bg-card shadow-[0_1px_2px_var(--line-soft),0_8px_28px_color-mix(in_srgb,var(--ink)_5%,transparent)]"
      : "bg-[color-mix(in_srgb,var(--card)_92%,transparent)] shadow-[0_1px_2px_var(--line-soft),0_8px_28px_color-mix(in_srgb,var(--ink)_5%,transparent)] backdrop-blur-[10px] backdrop-saturate-[1.05]",
    pulse &&
      "border-accent shadow-[0_0_0_1px_color-mix(in_srgb,var(--accent)_35%,transparent),0_10px_28px_color-mix(in_srgb,var(--accent)_14%,transparent)]"
  );
}

export const composerPins =
  "flex max-h-12 flex-wrap gap-[5px] overflow-hidden pt-0.5";

export const composerPin =
  "inline-flex max-w-[160px] items-center gap-[3px] rounded-md bg-accent-wash py-0.5 pl-2 pr-[5px] text-[11.5px] leading-[1.4] text-accent-ink";

export const composerPinLabel =
  "overflow-hidden text-ellipsis whitespace-nowrap";

export const composerPinX =
  "h-4 w-4 flex-none cursor-pointer rounded border-0 bg-transparent text-[13px] leading-none text-inherit opacity-70 hover:bg-line-soft hover:opacity-100";

export const composerTextarea =
  "w-full min-w-0 resize-none border-0 bg-transparent py-0.5 pb-1 pl-0 pr-0.5 font-[inherit] text-base leading-[1.55] text-ink outline-none [scrollbar-width:none] placeholder:text-faint select-text min-h-6 max-h-40 [&::-webkit-scrollbar]:hidden min-[720px]:text-md";

export const composerToolbar =
  "flex items-center justify-between gap-2 pt-0.5";

export const composerTools = "flex min-w-0 items-center gap-2.5";

export const composerRunMode =
  "inline-flex items-center gap-px rounded-[10px] border border-solid border-line bg-[color-mix(in_srgb,var(--ink)_2.5%,transparent)] p-0.5";

export function composerRunModeBtn(on: boolean): string {
  return cn(
    "min-w-7 cursor-pointer rounded-md border-0 bg-transparent px-2 py-[3px] font-[inherit] text-[11.5px] text-muted transition-[color,background] duration-[160ms] ease-[ease] hover:enabled:text-accent-ink disabled:cursor-not-allowed disabled:opacity-[0.55] motion-reduce:transition-none",
    on && "bg-card text-accent-ink shadow-[0_0_0_1px_var(--line)]"
  );
}

export function composerToolBtn(on: boolean): string {
  return cn(
    "inline-flex cursor-pointer items-center gap-1 rounded-[9px] border border-solid border-transparent bg-transparent px-[9px] py-1 font-[inherit] text-[11.5px] text-muted transition-[color,background,border-color] duration-[160ms] ease-[ease] hover:bg-accent-wash hover:text-accent-ink motion-reduce:transition-none",
    on && "bg-accent-wash text-accent-ink"
  );
}

export const composerMoreBtn = composerToolBtn;

export const composerMoreMenu =
  "absolute bottom-[calc(100%+8px)] left-0 z-[25] flex min-w-[200px] max-w-[min(100%,280px)] flex-col gap-1 rounded-[14px] border border-solid border-line bg-card p-1.5 shadow-2";

export const composerMoreSeg = cn(composerRunMode, "w-full justify-between px-0.5");

export function composerMoreItem(on: boolean): string {
  return cn(
    "flex w-full cursor-pointer items-center gap-2 rounded-[9px] border-0 bg-transparent px-2.5 py-2 text-left font-[inherit] text-[12.5px] text-ink transition-[background,color] duration-[160ms] ease-[ease] hover:bg-accent-wash hover:text-accent-ink motion-reduce:transition-none",
    on && "bg-accent-wash text-accent-ink"
  );
}

export const composerToolSlash =
  "font-[ui-monospace,SFMono-Regular,Menlo,monospace] text-[11.5px] font-semibold";

export const composerActions = "flex flex-none items-center gap-1.5";

export function sendBtn(stop: boolean): string {
  return cn(
    "send grid h-8 w-8 flex-none place-items-center rounded-[10px] border-0 text-white transition-[background,transform] duration-[120ms] ease-[ease] motion-reduce:transition-none",
    stop
      ? "cursor-pointer bg-muted hover:enabled:bg-danger"
      : "cursor-pointer bg-accent hover:enabled:bg-accent-ink active:enabled:scale-95 disabled:cursor-default disabled:bg-bg-sunk disabled:text-faint"
  );
}

export const sendSvg =
  "h-[15px] w-[15px] fill-none stroke-current stroke-[2.2] [stroke-linecap:round] [stroke-linejoin:round]";

export const sendStopRect = "fill-white stroke-none";

export const skillSlashMenu =
  "skill-slash-menu absolute bottom-[calc(100%+8px)] left-0 right-0 z-[25] max-h-60 overflow-auto rounded-[14px] border border-solid border-line bg-card p-[5px] shadow-2";

export function skillSlashItem(active: boolean): string {
  return cn(
    "skill-slash-item grid w-full cursor-pointer grid-cols-[1fr_auto] grid-rows-[auto_auto] gap-x-2 gap-y-px rounded-[9px] border-0 bg-transparent px-2.5 py-[7px] text-left font-[inherit] text-ink hover:bg-accent-wash disabled:cursor-default disabled:opacity-[0.45]",
    active && "active bg-accent-wash"
  );
}

export const skillSlashName =
  "skill-slash-name col-start-1 text-[12.5px] font-[560]";

export const skillSlashId =
  "skill-slash-id col-start-2 row-start-1 font-[ui-monospace,SFMono-Regular,Menlo,monospace] text-[11px] text-faint";

export const skillSlashDesc =
  "skill-slash-desc col-span-full overflow-hidden text-ellipsis whitespace-nowrap text-[11px] leading-[1.35] text-muted";

export const skillSlashEmpty =
  "skill-slash-empty px-2.5 py-2 text-[12px] text-faint";

export const artifactBar =
  "artifact-bar my-0.5 mb-1 w-full max-w-[min(88%,640px)] rounded-2xl border border-solid border-line bg-card px-[14px] py-2.5";

export const artifactBarTitle = "artifact-bar-title mb-2 mt-0 text-[12px] text-muted";

export const artifactList =
  "artifact-list m-0 flex list-none flex-col gap-1.5 p-0";

export const artifactRow =
  "artifact-row flex flex-wrap items-center justify-between gap-2 text-[13px]";

export const artifactPath =
  "artifact-path min-w-0 flex-[1_1_140px] overflow-hidden text-ellipsis whitespace-nowrap text-ink";

export const artifactOp =
  "artifact-op mr-1.5 inline-block rounded bg-line px-[5px] text-[11px] text-muted";

export const artifactActions =
  "artifact-actions flex flex-none flex-nowrap items-center gap-0.5";

export const planInline =
  "plan-inline my-0.5 mb-1 w-full max-w-[min(88%,640px)] rounded-2xl border border-solid border-line bg-card px-[14px] py-[11px]";

export const planInlineToggle =
  "plan-inline-toggle mb-2 mt-0 cursor-pointer border-0 bg-transparent p-0 font-[inherit] text-[12px] text-muted hover:text-ink";

export const planInlineSummary =
  "plan-inline-summary flex flex-wrap items-center gap-2 text-[12.5px]";

export const inlineApproval =
  "inline-approval relative z-10 flex-none rounded-2xl border border-solid border-line bg-card px-[14px] py-[11px] shadow-2";

export const inlineApprovalToast =
  "inline-approval-toast fixed bottom-3 left-3 right-3 z-40 mx-auto max-w-[520px]";

export const inlineApprovalTitle =
  "inline-approval-title mb-1 mt-0 text-[13px] font-semibold text-ink";

export const inlineApprovalSub =
  "inline-approval-sub mb-1.5 mt-0 text-[12px] text-muted";

export const inlineApprovalArgs = "inline-approval-args mb-2 max-h-[120px] overflow-auto text-[12px]";

export const inlineApprovalActions =
  "inline-approval-actions flex flex-wrap justify-end gap-2";

export const planConfirm = "plan-confirm m-0";

export const planConfirmTitle =
  "plan-confirm-title mb-1.5 mt-0 text-[13px] font-semibold text-ink";

export const planConfirmGoal =
  "plan-confirm-goal mb-2 mt-0 text-[13px] text-ink";

export const planConfirmSteps =
  "plan-confirm-steps mb-2 mt-0 rounded-[10px] bg-bg-sunk py-2 pl-[26px] pr-2.5 text-[12.5px] leading-[1.45] text-ink [&_li]:mb-1 [&_li:last-child]:mb-0";

export const planConfirmSub =
  "plan-confirm-sub mb-2 mt-0 text-[12px] text-muted";

export const planConfirmActions =
  "plan-confirm-actions flex flex-wrap justify-end gap-2";

export const chatPet = [
  "chat-pet pointer-events-none absolute bottom-[calc(100%-12px)] right-[14px] z-[5] [filter:drop-shadow(0_3px_8px_rgba(30,36,51,0.14))]",
  "[&_.face]:pointer-events-auto [&_.face]:border-0 [&_.face]:bg-transparent [&_.face]:shadow-none [&_.model3d-canvas]:pointer-events-auto",
  "[&_.face-md]:h-[88px] [&_.face-md]:w-[88px] [&_.face-md]:rounded-[14px] [&_.face-md_img]:object-contain [&_.face-md_img]:object-[center_28%] [&_.face-md_img]:p-0",
  "[&_.model3d-stage-md_.model3d-canvas]:h-[88px] [&_.model3d-stage-md_.model3d-canvas]:w-[88px] [&_.model3d-stage-md_.model3d-canvas]:cursor-pointer [&_.model3d-stage-md_.model3d-canvas]:overflow-hidden [&_.model3d-stage-md_.model3d-canvas]:rounded-[14px] [&_.model3d-stage-md_.model3d-canvas]:bg-transparent [&_.model3d-stage-md_.model3d-canvas]:touch-none",
  "max-[540px]:[&_.face-md]:h-[68px] max-[540px]:[&_.face-md]:w-[68px] max-[540px]:[&_.model3d-stage-md_.model3d-canvas]:h-[68px] max-[540px]:[&_.model3d-stage-md_.model3d-canvas]:w-[68px]",
].join(" ");

export function sessionStatsStrip(extra?: string): string {
  return cn(
    "session-stats-strip relative mt-2 flex min-h-[22px] flex-wrap items-center gap-x-2.5 gap-y-1.5 px-1 text-[11.5px] leading-[1.3] text-muted",
    extra
  );
}

export const sessionStatsPill =
  "session-stats-pill m-0 inline-flex items-center gap-[5px] whitespace-nowrap rounded-sm border-0 bg-transparent px-1 py-0.5 font-[inherit] text-inherit";

export const sessionStatsPillBtn =
  "session-stats-pill session-stats-pill-primary m-0 inline-flex cursor-pointer items-center gap-[5px] whitespace-nowrap rounded-sm border-0 bg-transparent px-1 py-0.5 font-[inherit] text-inherit hover:bg-bg-sunk hover:text-ink focus-visible:bg-bg-sunk focus-visible:text-ink focus-visible:outline-none aria-expanded:bg-bg-sunk aria-expanded:text-ink";

export const sessionStatsIco =
  "session-stats-ico inline-flex flex-none opacity-[0.85]";

export const sessionStatsRing =
  "session-stats-ring inline-flex flex-none opacity-[0.85]";

export const sessionStatsPopover =
  "session-stats-popover absolute bottom-[calc(100%+8px)] left-0 z-20 w-[min(300px,100%)] rounded-xl border border-solid border-line bg-card px-[14px] py-3 text-ink shadow-2";

export const sessionStatsPopoverHead =
  "session-stats-popover-head mb-2.5 flex items-baseline justify-between gap-3";

export const sessionStatsPopoverTitle =
  "session-stats-popover-title text-[13px] font-semibold";

export const sessionStatsPopoverMeta =
  "session-stats-popover-meta text-[12px] text-muted";

export const sessionStatsPopoverRows =
  "session-stats-popover-rows m-0 grid gap-2 [&_div]:flex [&_div]:items-baseline [&_div]:justify-between [&_div]:gap-4 [&_div]:text-[12.5px] [&_dt]:m-0 [&_dt]:font-medium [&_dt]:text-muted [&_dd]:m-0 [&_dd]:whitespace-nowrap [&_dd]:tabular-nums";

export const sessionUsageHead =
  "session-usage-head mb-2.5 flex items-baseline justify-between gap-3";

export const sessionUsageTitle =
  "session-usage-title inline-flex items-center gap-1.5 text-[13px] font-semibold text-ink";

export const sessionUsageMeta =
  "session-usage-meta flex-none text-right text-[12px] tabular-nums text-muted";

export const sessionUsageTotal =
  "session-usage-total flex-none text-right text-[13px] font-semibold tabular-nums text-ink";

export const sessionUsageRule = "session-usage-rule mb-2.5 h-px w-full bg-line-soft";

export const sessionUsageMeter =
  "session-usage-meter mb-2.5 flex h-[5px] w-full overflow-hidden rounded-pill bg-[color-mix(in_srgb,var(--ink)_8%,transparent)]";

export function sessionStatsTone(key: "system" | "tools" | "messages"): string {
  if (key === "system") return "bg-[color-mix(in_srgb,var(--muted)_55%,transparent)]";
  if (key === "tools") return "bg-[color-mix(in_srgb,var(--accent)_50%,var(--muted))]";
  return "bg-accent";
}

export function sessionStatsSegment(key: "system" | "tools" | "messages"): string {
  return cn("session-usage-segment h-full flex-none", sessionStatsTone(key));
}

export function sessionStatsSwatch(key: "system" | "tools" | "messages"): string {
  return cn("session-usage-swatch inline-block h-2 w-2 flex-none rounded-[2px]", sessionStatsTone(key));
}
