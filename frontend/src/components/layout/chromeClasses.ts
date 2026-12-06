// 顶栏 / 二级顶栏 / 设置索引（sidebar.css 布局段平移）。
// settings-panel 内 .card 压平仍留 sidebar.css（D4）。
import { cn } from "@/lib/cn";

export const chatChrome =
  "chat-chrome flex flex-none items-center justify-between gap-2.5 min-h-[46px] border-0 border-b border-solid border-line-soft px-[14px] py-1.5 min-[900px]:px-[18px]";

export const chatChromeStart = "chat-chrome-start flex min-w-0 flex-1 items-center gap-2";

export const chatChromeTitle =
  "chat-chrome-title overflow-hidden text-ellipsis whitespace-nowrap text-[13px] font-semibold tracking-[-0.01em] text-ink";

export const chatChromeEnd =
  "chat-chrome-end ml-auto flex flex-none items-center gap-1";

export const chromeIconBtn =
  "chrome-icon-btn grid h-touch w-touch flex-none cursor-pointer place-items-center rounded-sm border-0 bg-transparent text-muted no-underline transition-[color,background] duration-[160ms] ease-[ease] hover:bg-accent-wash hover:text-ink focus-visible:text-ink focus-visible:outline-none focus-visible:shadow-[0_0_0_2px_var(--accent-wash)] motion-reduce:transition-none [&_svg]:h-4 [&_svg]:w-4 [&_svg]:fill-none [&_svg]:stroke-current [&_svg]:stroke-[1.75] [&_svg]:[stroke-linecap:round] [&_svg]:[stroke-linejoin:round]";

export const presenceBadge =
  "presence-badge flex min-w-0 flex-none items-center gap-2";

export const presenceMeta =
  "presence-meta flex min-w-0 flex-col items-end gap-px text-right";

export const presenceName =
  "presence-name text-[12px] font-[650] tracking-[0.2px]";

export const presenceMood =
  "presence-mood inline-flex items-center gap-1 text-[10px] text-muted";

export const moodDot =
  "mood-dot h-1.5 w-1.5 flex-none rounded-full transition-[background] duration-[250ms] ease-[ease] motion-reduce:transition-none";

export function secondaryChrome(hasDesc: boolean): string {
  return cn(
    "secondary-chrome grid flex-none grid-cols-[minmax(0,1fr)_minmax(0,2.2fr)_minmax(0,1fr)] items-center gap-2 px-0.5 pb-2 pt-1 min-h-[44px]",
    hasDesc &&
      "has-desc items-start pt-2 max-[560px]:grid-cols-[auto_minmax(0,1fr)_auto]"
  );
}

export const chromeBack =
  "chrome-back inline-flex max-w-full min-h-touch cursor-pointer items-center justify-self-start gap-1 rounded-md px-1.5 py-2 text-[12px] text-muted no-underline transition-[color,background] duration-[160ms] ease-[ease] hover:bg-line-soft hover:text-ink focus-visible:outline-none focus-visible:shadow-focus motion-reduce:transition-none max-[560px]:[&_span]:hidden [&_svg]:h-[14px] [&_svg]:w-[14px] [&_svg]:flex-none [&_svg]:fill-none [&_svg]:stroke-current [&_svg]:stroke-[1.8] [&_svg]:[stroke-linecap:round] [&_svg]:[stroke-linejoin:round] [&_span]:overflow-hidden [&_span]:text-ellipsis [&_span]:whitespace-nowrap";

export const secondaryChromeCenter =
  "secondary-chrome-center min-w-0 justify-self-center text-center";

export const secondaryTitle =
  "secondary-title m-0 text-md font-[650] tracking-[-0.01em] text-ink";

export const secondaryDesc =
  "secondary-desc mt-1 mb-0 text-[11.5px] leading-normal text-muted max-[560px]:max-w-none max-[560px]:overflow-hidden max-[560px]:[display:-webkit-box] max-[560px]:[-webkit-box-orient:vertical] max-[560px]:[-webkit-line-clamp:2]";

export const secondaryChromeSpacer =
  "secondary-chrome-spacer h-px w-px justify-self-end";

export const settingsIndex = "settings-index gap-s4 px-0 pb-5 pt-1";

export const settingsIndexGrid =
  "settings-index-grid mx-auto grid w-full max-w-settings grid-cols-1 gap-s4";

export const settingsGroupLabel =
  "settings-group-label mx-0.5 mb-2 mt-0 text-sm font-[650] tracking-[0.01em] text-muted normal-case";

export const settingsIndexList =
  "settings-index-list m-0 list-none overflow-hidden rounded-lg border border-solid border-line bg-card p-0 shadow-1 [&_li:last-child_.settings-index-row]:border-b-0";

export const settingsIndexRow =
  "settings-index-row flex min-h-touch items-center justify-between gap-s3 border-0 border-b border-solid border-line-soft px-s4 py-[14px] text-ink no-underline transition-colors duration-[140ms] ease-[ease] hover:bg-accent-wash focus-visible:bg-accent-wash focus-visible:outline-none focus-visible:shadow-[inset_0_0_0_2px_var(--accent)] motion-reduce:transition-none";

export const settingsIndexCopy =
  "settings-index-copy flex min-w-0 flex-col gap-[3px]";

export const settingsIndexLabel =
  "settings-index-label text-[13.5px] font-semibold";

export const settingsIndexBlurb =
  "settings-index-blurb overflow-hidden text-xs leading-[1.45] text-muted [display:-webkit-box] [-webkit-box-orient:vertical] [-webkit-line-clamp:2]";

export const settingsIndexMeta =
  "settings-index-meta flex max-w-[42%] flex-none items-center gap-2";

export const settingsIndexStatus =
  "settings-index-status overflow-hidden text-ellipsis whitespace-nowrap text-right text-xs text-faint max-[560px]:max-w-[72px]";

export const settingsIndexChevron =
  "settings-index-chevron flex-none text-[18px] leading-none text-faint";
