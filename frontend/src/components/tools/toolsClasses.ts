// 工具页语义 CSS → Tailwind（plan-tailwind-migration M3）。
// 保留 hook 名（tools/tool/status-line/…）给 memory 覆盖与测试；
// 全站卡壳见 uiText.uiCard（hook `card` 供 SettingsPanel 压平）。
import { cn } from "@/lib/cn";

export const toolsGrid =
  "tools grid flex-none grid-cols-3 gap-1.5";

export function toolBtn(busy: boolean): string {
  return cn(
    "tool flex cursor-pointer flex-col items-start gap-[5px] rounded-xl border border-solid border-line bg-card px-[9px] pb-2 pt-[9px] text-left font-[inherit] text-ink transition-[border-color,transform,box-shadow,opacity] duration-[160ms] ease-[ease] hover:enabled:-translate-y-px hover:enabled:border-[color-mix(in_srgb,var(--accent)_40%,var(--line))] hover:enabled:shadow-1 active:enabled:translate-y-0 active:enabled:scale-[0.98] disabled:cursor-default disabled:opacity-60 motion-reduce:transition-none",
    busy && "busy",
  );
}

export const toolIco =
  "tool-ico block [&_svg]:block [&_svg]:h-4 [&_svg]:w-4 [&_svg]:fill-none [&_svg]:stroke-accent-ink [&_svg]:stroke-[1.8] [&_svg]:[stroke-linecap:round] [&_svg]:[stroke-linejoin:round] [.busy_&_svg]:animate-tool-pulse";

export const toolName =
  "tool-name whitespace-nowrap text-[11.5px] font-medium";

export const toolSub =
  "tool-sub whitespace-nowrap text-[9.5px] leading-[1.3] text-faint";

export const toolsSubs =
  "subs flex flex-col gap-px transition-opacity duration-200 ease-[ease]";

export const toolsStatusLine =
  "status-line flex items-center gap-[5px] border-0 border-t border-dashed border-line-soft pt-1.5 text-[9.5px] text-faint [&[hidden]]:hidden";

export const toolsRowLabel = "row-label flex-1 text-[11.5px]";

export const toolsBoundaryRow =
  "boundary-row flex items-center gap-2 border-0 border-b border-solid border-line-soft px-0.5 py-1.5 last:border-b-0 [&_.row-label]:select-text";

export const toolsBoundaryDel = "boundary-del flex-none";

export const toolsProfileRow =
  "profile-row flex items-center gap-2 border-0 border-b border-solid border-line-soft px-0.5 py-1.5 last:border-b-0";

export const toolsProfileKey =
  "profile-key flex-none whitespace-nowrap text-[12px] text-muted";

export const toolsProfileBadge =
  "profile-badge flex-none whitespace-nowrap rounded-lg border border-solid border-line-soft px-1.5 py-px text-[11px] text-muted";

export const toolsProfileOp = "profile-op flex-none whitespace-nowrap";

export const toolsProfileInput = "profile-input min-w-0 flex-1";

export const toolsRelReset = "rel-reset flex-none whitespace-nowrap";

export const toolsCalMute =
  "cal-mute mt-1.5 inline-block cursor-pointer rounded-md border-0 bg-transparent px-2.5 py-[3px] font-[inherit] text-[12px] text-muted hover:text-ink";

export const toolsObsPreview =
  "obs-preview mt-2 whitespace-pre-wrap break-words rounded-lg bg-[rgba(0,0,0,0.04)] px-2.5 py-2 text-[11px] leading-[1.45]";

export const toolsPersonaNow =
  "persona-now mt-1.5 flex flex-wrap gap-x-[14px] gap-y-1 text-[10.5px] text-faint [&_strong]:font-semibold [&_strong]:text-ink";

export const toolsPersonaDormant = "persona-dormant not-italic text-[#a07a2a]";

export const toolsPersonaFold =
  "persona-fold border-0 border-t border-solid border-line py-1.5 [&_summary]:flex [&_summary]:cursor-pointer [&_summary]:select-none [&_summary]:items-center [&_summary]:gap-1.5 [&_summary]:text-[11.5px] [&_summary]:text-ink [&_summary::-webkit-details-marker]:hidden";

export const toolsPersonaCount = "persona-count text-[9.5px] text-faint";

export const toolsPersonaRulesLabel = "persona-rules-label mb-0 mt-2";

export const toolsPersonaItems =
  "persona-items mb-0 mt-[5px] list-disc pl-4 text-[10.5px] leading-[1.7] text-muted";

export const toolsResult =
  "result flex flex-none animate-fade-in flex-col gap-[7px] rounded-xl border border-solid border-line bg-[#fbf8ef] px-2.5 py-2 [&[hidden]]:hidden";

export const toolsResultHead =
  "result-head flex items-center justify-between gap-2";

export const toolsResultTitle =
  "result-title text-[10px] font-semibold tracking-[0.3px] text-muted";

export const toolsResultClose =
  "result-close grid h-4 w-4 cursor-pointer place-items-center rounded-[5px] border-0 bg-transparent text-faint transition-[background,color] duration-150 hover:bg-[rgba(60,50,30,0.07)] hover:text-ink [&_svg]:h-[11px] [&_svg]:w-[11px] [&_svg]:fill-none [&_svg]:stroke-current [&_svg]:stroke-[2.2] [&_svg]:[stroke-linecap:round]";

export const toolsResultText =
  "result-text select-text whitespace-pre-wrap break-words text-[10.5px] leading-[1.6] text-ink";

export const toolsStats = "stats grid grid-cols-2 gap-[5px]";

export const toolsStat =
  "stat flex items-baseline justify-between gap-1.5 rounded-[7px] bg-[rgba(60,50,30,0.035)] px-[7px] py-[3px] text-[10.5px] text-muted [&_b]:font-semibold [&_b]:tabular-nums [&_b]:text-ink";

export const planHead =
  "plan-head flex items-baseline justify-between gap-2";

export const planGoal =
  "plan-goal min-w-0 flex-1 text-[11.5px] leading-[1.45] text-ink";

export function planTaskState(status: string): string {
  return cn(
    "plan-task-state flex-none rounded-full border border-solid border-line bg-card px-1.5 py-px text-[9px] text-muted",
    status === "running" &&
      "plan-task-running border-[rgba(176,125,34,0.4)] bg-[rgba(176,125,34,0.08)] text-warn",
    status === "done" &&
      "plan-task-done border-[color-mix(in_srgb,var(--ok)_40%,var(--line))] bg-accent-wash text-ok",
    status === "failed" &&
      "plan-task-failed border-[rgba(181,83,60,0.4)] bg-[rgba(181,83,60,0.08)] text-danger",
    status === "canceled" && "plan-task-canceled text-muted",
    status === "interrupted" && "plan-task-interrupted text-warn",
  );
}

export function planBar(status: string): string {
  return cn(
    "plan-bar relative h-1 overflow-hidden rounded-full bg-bg-sunk",
    status === "failed" && "plan-bar-failed [&_.plan-bar-fill]:bg-danger",
    status === "canceled" && "plan-bar-canceled [&_.plan-bar-fill]:bg-faint",
  );
}

export const planBarFill =
  "plan-bar-fill block h-full rounded-full bg-ok transition-[width] duration-[250ms] ease-[ease]";

export const planCount = "plan-count text-[9.5px] text-faint";

export const planSteps = "plan-steps flex list-none flex-col gap-1";

export const planStep =
  "plan-step flex items-baseline gap-1.5 text-[10.5px] leading-[1.5]";

export const planStepSeq =
  "plan-step-seq w-[14px] flex-none text-right text-[9px] text-faint";

export const planStepIntent =
  "plan-step-intent min-w-0 flex-1 text-ink";

export const planStepAttempts =
  "plan-step-attempts flex-none text-[9px] text-warn";

export function planChip(status: string): string {
  return cn(
    "plan-chip flex-none rounded-full border border-solid border-line px-[5px] text-[9px] text-faint",
    status === "running" &&
      "plan-chip-running border-[rgba(176,125,34,0.4)] text-warn",
    status === "done" &&
      "plan-chip-done border-[color-mix(in_srgb,var(--ok)_35%,var(--line))] text-ok",
    status === "failed" &&
      "plan-chip-failed border-[rgba(181,83,60,0.35)] text-danger",
    status === "skipped" && "plan-chip-skipped text-muted",
  );
}

export const planResumeRow =
  "plan-resume-row my-1 mb-1.5 flex flex-wrap gap-1.5";

export const planResumeBtn =
  "plan-resume-btn cursor-pointer rounded border border-solid border-line bg-transparent px-2 py-0.5 font-[inherit] text-[10px] text-accent-ink hover:enabled:border-accent disabled:cursor-not-allowed disabled:opacity-50";

export const planHistoryToggle = "plan-history-toggle self-start";

export const planHistory = "plan-history flex list-none flex-col gap-[3px]";

export const planHistoryRow =
  "plan-history-row flex items-baseline gap-1.5 text-[10px] text-muted";

export const planHistoryGoal =
  "plan-history-goal min-w-0 flex-1 overflow-hidden text-ellipsis whitespace-nowrap";

export const planHistoryCount =
  "plan-history-count flex-none text-[9px] text-faint";
