// 消息气泡样式（bubble.css 布局段平移）。markdown prose 仍在 bubble.css（D4）。
import { cn } from "@/lib/cn";

export function msgTurn(kind: "user" | "bot"): string {
  return cn(
    "group flex w-full flex-col gap-1",
    kind === "user" ? "items-end" : "items-start"
  );
}

const bubbleBase =
  "bubble max-w-[min(84%,580px)] select-text break-words whitespace-pre-wrap rounded-2xl px-[14px] py-2.5 text-[13.5px] leading-[1.62] animate-rise motion-reduce:animate-none max-[560px]:max-w-[92%]";

export function bubbleUser(): string {
  return cn(
    bubbleBase,
    "user self-end rounded-br-[5px] bg-accent text-white shadow-[0_2px_8px_color-mix(in_srgb,var(--accent)_24%,transparent)] theme-ink:border theme-ink:border-solid theme-ink:border-[rgba(155,180,208,0.25)] theme-ink:bg-[#3b5878] theme-ink:text-[#f4f7fb] theme-ink:shadow-none"
  );
}

export function bubbleBot(variant?: "proactive" | "prediction" | "typing" | ""): string {
  return cn(
    bubbleBase,
    "bot self-start max-w-[min(88%,640px)] rounded-bl-[5px] border border-solid border-line bg-card shadow-[0_1px_3px_var(--line-soft)] theme-ink:shadow-none",
    variant === "proactive" &&
      "proactive border-[color-mix(in_srgb,var(--accent)_32%,var(--line))] bg-[color-mix(in_srgb,var(--accent)_6%,var(--card))]",
    variant === "prediction" &&
      "prediction border-[color-mix(in_srgb,var(--warn)_36%,var(--line))] bg-[color-mix(in_srgb,var(--warn)_7%,var(--card))]",
    variant === "typing" && "typing flex items-center gap-1 px-[15px] py-3"
  );
}

export const bubblePins = "mt-1.5 flex flex-wrap gap-1";

export const bubblePin =
  "inline-block rounded-pill bg-[rgba(255,255,255,0.2)] px-2 py-px text-[10.5px] leading-[1.45]";

export const predictRow = "mt-2 flex flex-wrap gap-1.5";

/** 预测/主动行芯片（原 .chip + .predict-row .chip）。 */
export const predictChipClass =
  "min-h-touch cursor-pointer rounded-pill border border-solid border-line bg-card px-[11px] py-1 font-[inherit] font-normal text-[11.5px] leading-normal text-ink shadow-1 transition-[color,border-color,background,transform] duration-[160ms] ease-[ease] hover:-translate-y-px hover:border-accent hover:bg-accent-wash hover:text-accent-ink focus-visible:border-accent focus-visible:outline-none focus-visible:shadow-focus disabled:transform-none disabled:cursor-default disabled:opacity-[0.45] motion-reduce:transition-none";

export const bubbleBadge =
  "badge mt-1.5 inline-block rounded-pill border border-solid border-line px-[7px] py-px text-[10px] leading-[1.4] text-muted";

export const stanceMark =
  "mt-1.5 inline-flex max-w-full flex-col items-start gap-1";

export const stanceMarkBtn =
  "cursor-pointer rounded-pill border border-solid border-line bg-transparent px-[7px] py-px text-[10px] leading-[1.4] text-muted hover:border-ink hover:text-ink focus-visible:border-ink focus-visible:text-ink focus-visible:outline-none";

export const stanceMarkBtnExplicit =
  "border-[color-mix(in_srgb,var(--ink)_35%,var(--line))] text-ink";

export const stanceMarkDetail =
  "max-w-[28rem] text-[10.5px] leading-[1.45] text-muted";

export const turnFailure =
  "turn-failure flex max-w-[min(88%,640px)] items-center gap-2 self-start px-1 py-0.5 text-[11.5px] leading-[1.45] text-muted";

export const turnFailureText = "turn-failure-text min-w-0 flex-1";

export const turnFailureRetry =
  "turn-failure-retry shrink-0 cursor-pointer rounded-[7px] border border-solid border-line bg-card px-[9px] py-0.5 font-[inherit] text-[11.5px] text-accent-ink transition-[border-color,background] duration-[160ms] ease-[ease] hover:border-accent hover:bg-accent-wash motion-reduce:transition-none";

export function msgActions(isUser: boolean): string {
  return cn(
    "msg-actions flex max-w-[82%] items-center gap-2.5 px-1 text-[11px] opacity-0 transition-opacity duration-[160ms] ease-[ease] hover:opacity-100 focus-within:opacity-100 group-hover:opacity-100 motion-reduce:transition-none",
    isUser && "self-end"
  );
}

export const msgTime = "tabular-nums text-faint";

export const msgAct =
  "cursor-pointer border-0 bg-transparent p-0 font-[inherit] text-muted hover:text-accent-ink";

export const msgActTrace = cn(msgAct, "text-accent");

export const caret =
  "caret ml-0.5 inline-block h-3 w-0.5 align-[-2px] bg-accent animate-caret-blink motion-reduce:animate-none";

export const typingDot =
  "inline-block h-[5px] w-[5px] rounded-full bg-faint animate-typing-bounce motion-reduce:animate-none";

export const toBottom =
  "absolute bottom-3 right-[max(16px,calc(50%-370px))] grid h-8 w-8 cursor-pointer place-items-center rounded-pill border border-solid border-line bg-card text-muted shadow-2 transition-[color,border-color,transform] duration-[160ms] ease-[ease] animate-fade-in-fast hover:-translate-y-px hover:border-accent hover:text-accent-ink motion-reduce:animate-none motion-reduce:transition-none";

export const toBottomSvg =
  "h-[15px] w-[15px] fill-none stroke-current stroke-2 [stroke-linecap:round] [stroke-linejoin:round]";
