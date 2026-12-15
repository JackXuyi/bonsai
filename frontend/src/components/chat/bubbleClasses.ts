// 消息气泡样式（bubble.css 平移）。
import { cn } from "@/lib/cn";

/** 气泡与产物预览共用的 MarkdownText（`.md`）排版；两处必须同一份，避免观感分叉。 */
export const chatMdProse = cn(
  "[&_.md]:whitespace-normal [&_.md>:first-child]:mt-0 [&_.md>:last-child]:mb-0 [&_.md_p]:my-1.5 [&_.md_ul]:my-1.5 [&_.md_ul]:pl-[18px] [&_.md_ol]:my-1.5 [&_.md_ol]:pl-[18px] [&_.md_li]:my-0.5",
  "[&_.md_h1]:mb-1 [&_.md_h1]:mt-2.5 [&_.md_h1]:text-[13.5px] [&_.md_h1]:font-[650] [&_.md_h1]:leading-[1.4] [&_.md_h2]:mb-1 [&_.md_h2]:mt-2.5 [&_.md_h2]:text-[13.5px] [&_.md_h2]:font-[650] [&_.md_h2]:leading-[1.4] [&_.md_h3]:mb-1 [&_.md_h3]:mt-2.5 [&_.md_h3]:text-[13.5px] [&_.md_h3]:font-[650] [&_.md_h3]:leading-[1.4] [&_.md_h4]:mb-1 [&_.md_h4]:mt-2.5 [&_.md_h4]:text-[13.5px] [&_.md_h4]:font-[650] [&_.md_h4]:leading-[1.4]",
  "[&_.md_code]:rounded-[5px] [&_.md_code]:bg-bg-sunk [&_.md_code]:px-[5px] [&_.md_code]:py-px [&_.md_code]:text-[12px] [&_.md_code]:[font-family:ui-monospace,SFMono-Regular,Menlo,monospace] [&_.md_pre]:my-2 [&_.md_pre]:overflow-x-auto [&_.md_pre]:rounded-[10px] [&_.md_pre]:border [&_.md_pre]:border-solid [&_.md_pre]:border-line-soft [&_.md_pre]:bg-bg-sunk [&_.md_pre]:px-3 [&_.md_pre]:py-2.5 [&_.md_pre_code]:bg-transparent [&_.md_pre_code]:p-0",
  "[&_.md_a]:text-accent-ink [&_.md_a]:underline [&_.md_a]:underline-offset-2 [&_.md_blockquote]:my-1.5 [&_.md_blockquote]:pl-2.5 [&_.md_blockquote]:text-muted [&_.md_blockquote]:[border-left:2px_solid_var(--line)]",
  "[&_.md_table]:my-2 [&_.md_table]:border-collapse [&_.md_table]:text-[12px] [&_.md_th]:border [&_.md_th]:border-solid [&_.md_th]:border-line [&_.md_th]:px-[9px] [&_.md_th]:py-1 [&_.md_th]:text-left [&_.md_td]:border [&_.md_td]:border-solid [&_.md_td]:border-line [&_.md_td]:px-[9px] [&_.md_td]:py-1 [&_.md_td]:text-left",
  "[&_.md_hr]:my-2 [&_.md_hr]:border-0 [&_.md_hr]:border-t [&_.md_hr]:border-solid [&_.md_hr]:border-line",
);

export function msgTurn(kind: "user" | "bot"): string {
  return cn(
    "group flex w-full flex-col gap-1",
    kind === "user" ? "items-end" : "items-start"
  );
}

const bubbleBase = cn(
  "bubble max-w-[min(84%,580px)] select-text break-words whitespace-pre-wrap rounded-2xl px-[15px] py-[11px] text-[13.5px] leading-[1.65] max-[560px]:max-w-[92%]",
  chatMdProse,
);

export function bubbleUser(): string {
  return cn(
    bubbleBase,
    "user self-end rounded-br-[6px] bg-accent text-white shadow-[0_2px_10px_color-mix(in_srgb,var(--accent)_22%,transparent)] theme-ink:border theme-ink:border-solid theme-ink:border-[rgba(155,180,208,0.25)] theme-ink:bg-[#3b5878] theme-ink:text-[#f4f7fb] theme-ink:shadow-none"
  );
}

export function bubbleBot(variant?: "proactive" | "prediction" | "typing" | ""): string {
  return cn(
    bubbleBase,
    "bot self-start max-w-[min(88%,640px)] rounded-bl-[6px] border border-solid border-line bg-card shadow-[0_1px_2px_var(--line-soft),0_4px_14px_color-mix(in_srgb,var(--ink)_3%,transparent)] theme-ink:shadow-none",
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

/** 触屏常显；细指针 hover 延迟 200ms 浮现，离焦立刻收。 */
export function msgActions(isUser: boolean): string {
  return cn(
    "msg-actions flex max-w-[82%] items-center gap-1 px-1 text-[11px] opacity-100 transition-[opacity] duration-[160ms] ease-[ease] motion-reduce:transition-none",
    "[@media(hover:hover)_and_(pointer:fine)]:opacity-0",
    "[@media(hover:hover)_and_(pointer:fine)]:delay-0",
    "[@media(hover:hover)_and_(pointer:fine)]:group-hover:opacity-100",
    "[@media(hover:hover)_and_(pointer:fine)]:group-hover:delay-[200ms]",
    "[@media(hover:hover)_and_(pointer:fine)]:focus-within:opacity-100",
    "[@media(hover:hover)_and_(pointer:fine)]:focus-within:delay-0",
    isUser && "self-end"
  );
}

export const msgTime = "mr-1 tabular-nums text-faint";

export const msgAct =
  "grid h-6 w-6 flex-none cursor-pointer place-items-center rounded-md border-0 bg-transparent p-0 text-muted transition-[color,background] duration-[160ms] ease-[ease] hover:bg-accent-wash hover:text-accent-ink focus-visible:bg-accent-wash focus-visible:text-accent-ink focus-visible:outline-none motion-reduce:transition-none";

export const msgActSvg =
  "h-3.5 w-3.5 fill-none stroke-current stroke-[1.75] [stroke-linecap:round] [stroke-linejoin:round]";

/** 用户气泡行内编辑（重新发送） */
export const userEditForm =
  "bubble user self-end flex w-full max-w-[min(84%,580px)] flex-col gap-2 rounded-2xl rounded-br-[6px] bg-accent px-[15px] py-[11px] text-white shadow-[0_2px_10px_color-mix(in_srgb,var(--accent)_22%,transparent)] theme-ink:border theme-ink:border-solid theme-ink:border-[rgba(155,180,208,0.25)] theme-ink:bg-[#3b5878] theme-ink:text-[#f4f7fb] theme-ink:shadow-none max-[560px]:max-w-[92%]";

export const userEditTextarea =
  "m-0 w-full resize-none border-0 bg-transparent p-0 font-[inherit] text-[13.5px] leading-[1.65] text-inherit outline-none placeholder:text-white/55 [caret-color:currentColor]";

export const userEditActions = "flex items-center justify-end gap-2";

export const userEditBtn =
  "cursor-pointer rounded-[7px] border border-solid border-white/35 bg-transparent px-[9px] py-0.5 font-[inherit] text-[11.5px] text-white/90 hover:bg-white/10 disabled:cursor-default disabled:opacity-45";

export const userEditBtnPrimary =
  "cursor-pointer rounded-[7px] border border-solid border-white/55 bg-white/18 px-[9px] py-0.5 font-[inherit] text-[11.5px] text-white hover:bg-white/28 disabled:cursor-default disabled:opacity-45";

export const caret =
  "caret ml-0.5 inline-block h-3 w-0.5 align-[-2px] bg-accent animate-caret-blink motion-reduce:animate-none";

/** 静态三点：状态指示，不抢发送坞的单一动效主角。 */
export const typingDot =
  "inline-block h-[5px] w-[5px] rounded-full bg-faint opacity-70";

export const typingLabel = "ml-1.5 text-[11.5px] leading-none text-faint";

export const toBottom =
  "absolute bottom-3 right-[max(16px,calc(50%-370px))] grid h-8 w-8 cursor-pointer place-items-center rounded-pill border border-solid border-line bg-card text-muted shadow-2 transition-[color,border-color,transform] duration-[160ms] ease-[ease] animate-fade-in-fast hover:-translate-y-px hover:border-accent hover:text-accent-ink motion-reduce:animate-none motion-reduce:transition-none";

export const toBottomSvg =
  "h-[15px] w-[15px] fill-none stroke-current stroke-2 [stroke-linecap:round] [stroke-linejoin:round]";
