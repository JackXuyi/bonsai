// 链路追踪页语义 CSS → Tailwind（plan-tailwind-migration M3）。
import { cn } from "@/lib/cn";

export const traceView = "trace-view flex flex-col gap-3.5";

export const traceSummary =
  "trace-summary card rounded-xl border border-solid border-line bg-card px-3.5 py-3";

export const traceBadges = "trace-badges mb-2 flex flex-wrap gap-1.5";

export function traceBadge(
  tone: "default" | "kind" | "ok" | "warn" | "bad" = "default",
): string {
  return cn(
    "trace-badge rounded-md px-2 py-0.5 text-[11px]",
    tone === "default" && "bg-[rgba(0,0,0,0.04)] text-muted",
    tone === "kind" && "kind bg-[#eef5e6] text-accent-ink",
    tone === "ok" && "ok bg-[#eaf3de] text-[#3b6d11]",
    tone === "warn" && "warn bg-[#faeeda] text-[#854f0b]",
    tone === "bad" && "bad bg-[#fcebeb] text-[#a32d2d]",
  );
}

export const traceObs = "trace-obs mb-2 flex flex-wrap gap-1.5";

export const traceObsPill =
  "trace-obs-pill rounded-md border border-solid border-line bg-[rgba(0,0,0,0.035)] px-2 py-0.5 text-[11px] text-ink";

export const traceFold = "trace-fold my-1.5";

export const traceFoldSum =
  "trace-fold-sum cursor-pointer select-none text-[11.5px] text-muted hover:text-ink focus-visible:text-ink";

export function traceLine(user = false): string {
  return cn(
    "trace-line my-0.5 break-words text-[12.5px] leading-[1.55]",
    user && "user-line text-muted",
  );
}

export const traceHintLine =
  "trace-hint-line mb-0 mt-1.5 text-[11px] text-faint";

export const traceTimeline = "trace-timeline flex flex-col";

export const traceNode =
  "trace-node relative flex gap-2.5 [&:not(:last-child)]:before:absolute [&:not(:last-child)]:before:bottom-0 [&:not(:last-child)]:before:left-[4.5px] [&:not(:last-child)]:before:top-6 [&:not(:last-child)]:before:w-px [&:not(:last-child)]:before:bg-line [&:not(:last-child)]:before:content-['']";

export function traceDot(tone: string): string {
  return cn(
    "trace-dot relative z-[1] mt-4 h-2.5 w-2.5 flex-none rounded-full bg-card",
    tone === "tone-neutral" && "tone-neutral border-2 border-solid border-faint",
    tone === "tone-llm" &&
      "tone-llm border-2 border-solid border-[#185fa5] bg-[#e6f1fb]",
    tone === "tone-tool" &&
      "tone-tool border-2 border-solid border-[#3b6d11] bg-[#eaf3de]",
    tone === "tone-ok" &&
      "tone-ok border-2 border-solid border-[#3b6d11] bg-[#eaf3de]",
    tone === "tone-warn" &&
      "tone-warn border-2 border-solid border-[#ba7517] bg-[#faeeda]",
    tone === "tone-bad" &&
      "tone-bad border-2 border-solid border-[#a32d2d] bg-[#fcebeb]",
    tone === "tone-plan" &&
      "tone-plan border-2 border-solid border-[#6d4bb0] bg-[#f0eafc]",
  );
}

export const traceNodeBody =
  "trace-node-body min-w-0 flex-1 pb-3";

export function traceCard(expandable: boolean): string {
  return cn(
    "trace-card rounded-[10px] border border-solid border-line bg-card px-3 py-2",
    expandable &&
      "expandable cursor-pointer hover:border-[color-mix(in_srgb,var(--accent)_45%,var(--line))]",
  );
}

export const traceCardHead =
  "trace-card-head flex items-baseline gap-2";

export const traceTitle = "trace-title text-[12.5px] font-semibold";

export const traceCaret = "trace-caret font-normal text-faint";

export const traceMeta =
  "trace-meta ml-auto flex gap-2.5 whitespace-nowrap text-[11px] text-muted";

export const traceHint =
  "trace-hint mb-0 mt-1 overflow-hidden text-ellipsis whitespace-nowrap text-[11px] text-faint";

export const traceDetail =
  "trace-detail mt-2 flex flex-col gap-2";

export const tracePre =
  "trace-pre overflow-hidden rounded-lg border border-solid border-line bg-[rgba(0,0,0,0.02)]";

export const tracePreHead =
  "trace-pre-head flex items-center justify-between border-0 border-b border-solid border-line px-2 py-1";

export const tracePreLabel = "trace-pre-label text-[11px] text-muted";

export const tracePreBlock = "trace-pre-block";

export const tracePreCode =
  "m-0 select-text whitespace-pre-wrap break-words px-2.5 py-2 font-[var(--mono,ui-monospace,monospace)] text-[11px] leading-[1.6]";

export const traceCopyBtn =
  "msg-act cursor-pointer border-0 bg-transparent p-0 font-[inherit] text-[11px] text-muted hover:text-ink";

export const tracePrompt =
  "trace-prompt m-0 flex list-none flex-col gap-2 px-2.5 py-2";

export function tracePromptMsg(role: string): string {
  return cn(
    "trace-prompt-msg overflow-hidden rounded-lg border border-solid border-line bg-[rgba(255,255,255,0.6)]",
    `role-${role}`,
    role === "system" && "role-system bg-[rgba(0,0,0,0.03)]",
  );
}

export const tracePromptRole =
  "trace-prompt-role flex items-center gap-1.5 border-0 border-b border-solid border-line px-2.5 py-[5px]";

export function tracePromptBadge(role: string): string {
  return cn(
    "trace-prompt-badge rounded-full px-2 py-[3px] text-[10px] leading-none",
    `role-${role}`,
    role === "user" && "role-user bg-[rgba(123,199,60,0.18)] text-[#4d7d27]",
    role === "assistant" &&
      "role-assistant bg-[rgba(84,110,122,0.14)] text-[#546e7a]",
    role === "tool" && "role-tool bg-[rgba(224,163,60,0.16)] text-[#9a6b1f]",
    role !== "user" &&
      role !== "assistant" &&
      role !== "tool" &&
      "bg-line text-muted",
  );
}

export const tracePromptIndex =
  "trace-prompt-index text-[10px] text-muted opacity-70";

export const tracePromptBody =
  "trace-prompt-body select-text break-words px-2.5 pb-2 pt-[7px] text-[12px] leading-[1.7] [overflow-wrap:anywhere] [&_blockquote]:my-0 [&_blockquote]:mb-1.5 [&_blockquote]:[border-left:3px_solid_var(--line)] [&_blockquote]:px-2.5 [&_blockquote]:py-0.5 [&_blockquote]:text-muted [&_h1]:my-1.5 [&_h1]:mb-1 [&_h1]:text-[13px] [&_h2]:my-1.5 [&_h2]:mb-1 [&_h2]:text-[13px] [&_p]:mb-1.5 [&_ul]:mb-1.5 [&_ul]:pl-[18px]";

export const tracePromptEmpty =
  "trace-prompt-empty text-[11px] text-muted";

export const tracePromptCalls =
  "trace-prompt-calls m-0 flex list-none flex-col gap-1.5 px-2.5 pb-2 pt-1";

export const tracePromptCall =
  "trace-prompt-call overflow-hidden rounded-md border border-solid border-line bg-[rgba(255,255,255,0.5)]";

export const tracePromptCallName =
  "trace-prompt-call-name block select-text border-0 border-b border-solid border-line px-2 py-1 text-[11px] font-semibold text-accent";

export const tracePromptCallArgs =
  "trace-prompt-call-args m-0 select-text whitespace-pre-wrap break-words px-2 py-[5px] font-[var(--mono,ui-monospace,monospace)] text-[11px] leading-[1.5]";

export const traceToolResult =
  "trace-tool-result overflow-hidden rounded-lg border border-solid border-line bg-[rgba(0,0,0,0.02)]";

export const traceToolHead =
  "trace-tool-head flex items-center justify-between border-0 border-b border-solid border-line bg-[rgba(0,0,0,0.02)] px-2.5 py-1.5";

export const traceToolWindow =
  "trace-tool-window text-[12px] font-semibold";

export const traceToolCount = "trace-tool-count text-[11px] text-muted";

export const traceToolDegraded =
  "trace-tool-degraded rounded border border-solid border-line px-1.5 py-px text-[11px] text-warn";

export const traceToolEmpty =
  "trace-tool-empty m-0 p-2.5 text-[12px] text-muted";

export const traceToolLines =
  "trace-tool-lines m-0 list-none p-0 [&_li]:flex [&_li]:items-baseline [&_li]:gap-2 [&_li]:border-0 [&_li]:border-b [&_li]:border-solid [&_li]:border-line [&_li]:px-2.5 [&_li]:py-1.5 [&_li]:text-[12px] [&_li]:leading-[1.5] [&_li:last-child]:border-b-0";

export const traceToolTs =
  "trace-tool-ts shrink-0 whitespace-nowrap font-[var(--mono,ui-monospace,monospace)] text-[11px] text-muted";

export function traceToolWho(fromUser: boolean): string {
  return cn(
    "trace-tool-who shrink-0 rounded-full px-1.5 text-[11px]",
    fromUser
      ? "bg-accent-ink text-white"
      : "bg-[rgba(0,0,0,0.06)]",
  );
}

export const traceToolText =
  "trace-tool-text whitespace-pre-wrap break-words";

export function traceToolFacts(beyond = false): string {
  return cn(
    "trace-tool-facts border-0 border-t border-line bg-[rgba(0,0,0,0.02)] px-2.5 py-1.5",
    beyond ? "trace-tool-beyond border-dashed" : "border-solid",
  );
}

export const traceToolFactsLabel =
  "trace-tool-facts-label text-[11px] text-muted";

export const traceToolFactsList =
  "trace-tool-facts-list mb-0 mt-1 list-none p-0 text-[12px] [&_li]:py-0.5";

export const traceEmpty =
  "trace-empty py-12 text-center [&_.empty-title]:mb-1.5 [&_.empty-title]:mt-0 [&_.empty-title]:text-[14px] [&_.empty-title]:font-semibold [&_.empty-sub]:m-0 [&_.empty-sub]:text-[12px] [&_.empty-sub]:text-muted";

export const tracePlan =
  "trace-plan rounded-lg border border-solid border-line bg-[rgba(109,75,176,0.04)] px-2.5 py-2";

export const tracePlanHead =
  "trace-plan-head mb-1.5 flex flex-wrap items-baseline gap-2";

export const tracePlanBadge =
  "trace-plan-badge flex-none rounded bg-[#f0eafc] px-1.5 py-px text-[10.5px] font-semibold text-[#6d4bb0]";

export const tracePlanGoal = "trace-plan-goal text-[12px] font-semibold";

export const tracePlanMode =
  "trace-plan-mode ml-auto text-[10.5px] text-muted";

export const tracePlanSteps =
  "trace-plan-steps m-0 flex list-none flex-col gap-1 p-0";

export function tracePlanStep(status: string): string {
  return cn(
    "trace-plan-step flex items-baseline gap-2 px-0.5 py-[3px] text-[11.5px]",
    `status-${status}`,
    status === "done" &&
      "status-done [&_.trace-plan-status]:text-[#3b6d11]",
    (status === "failed" || status === "skipped") &&
      `status-${status} [&_.trace-plan-status]:text-[#a32d2d]`,
    status === "running" &&
      "status-running [&_.trace-plan-status]:text-[#ba7517]",
  );
}

export function tracePlanState(status: string): string {
  return cn(
    "trace-plan-state flex items-baseline gap-2 px-0.5 py-[3px] text-[11.5px]",
    `status-${status}`,
    status === "done" &&
      "status-done [&_.trace-plan-status]:text-[#3b6d11]",
    (status === "failed" || status === "skipped") &&
      `status-${status} [&_.trace-plan-status]:text-[#a32d2d]`,
    status === "running" &&
      "status-running [&_.trace-plan-status]:text-[#ba7517]",
  );
}

export const tracePlanSeq =
  "trace-plan-seq h-[18px] w-[18px] flex-none rounded-full bg-[#f0eafc] text-center text-[10.5px] font-semibold leading-[18px] text-[#6d4bb0]";

export const tracePlanIntent =
  "trace-plan-intent min-w-0 flex-1";

export const tracePlanTool =
  "trace-plan-tool font-[ui-monospace,SFMono-Regular,Menlo,monospace] text-[10.5px] text-muted";

export const tracePlanStatus = "trace-plan-status font-semibold";

export const tracePlanAttempts =
  "trace-plan-attempts text-[10.5px] text-faint";

export const tracePlanAudit =
  "trace-plan-audit text-[10.5px] text-faint";
