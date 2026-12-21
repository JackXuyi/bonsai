// 顶栏 / 二级顶栏 / 设置索引 / 应用壳（base.css 壳层平移）。
import { cn } from "@/lib/cn";

export const appShell = "app flex h-screen flex-col";

export const appContent =
  "content flex min-h-0 min-w-0 flex-1 flex-col gap-2 px-[max(12px,env(safe-area-inset-left))] pb-[max(10px,env(safe-area-inset-bottom))] pr-[max(12px,env(safe-area-inset-right))] pt-2 min-[900px]:px-5";

/** 聊天页自己管边距，壳层不再垫一圈，避免阅读栏和输入区对不齐。 */
export const appContentChat = "content flex min-h-0 min-w-0 flex-1 flex-col";

export const appPage = "page flex min-h-0 flex-1 flex-col gap-2";

export const tabBody =
  "tab-body flex min-h-0 flex-1 flex-col gap-2 overflow-y-auto [scrollbar-width:none] [&::-webkit-scrollbar]:hidden";

export function toastHost(show: boolean): string {
  return cn(
    "toast pointer-events-none fixed bottom-3.5 left-1/2 z-50 max-w-[80%] overflow-hidden text-ellipsis whitespace-nowrap rounded-full bg-[rgba(50,47,32,0.92)] px-[13px] py-1.5 text-[11px] text-[#fdfaf1] transition-[opacity,transform] duration-200",
    show
      ? "show translate-x-[-50%] translate-y-0 opacity-100"
      : "translate-x-[-50%] translate-y-2 opacity-0",
  );
}

/** native `<dialog>` 壳（原 base.css dialog 段）。 */
export const nativeDialog =
  "box-border m-auto w-[min(520px,92vw)] min-w-[300px] max-w-[92vw] max-h-[min(80vh,560px)] overflow-hidden rounded-[15px] border border-solid border-line bg-bg p-0 text-ink shadow-[0_16px_48px_rgba(40,36,24,0.22)] open:flex open:flex-col focus:outline-none backdrop:bg-[rgba(40,36,24,0.24)] backdrop:backdrop-blur-[1.5px]";

export const dialogHead =
  "dialog-head flex flex-none items-center justify-between border-0 border-b border-solid border-line bg-card px-3 py-2.5 text-[12.5px] font-semibold [&_button]:grid [&_button]:h-[22px] [&_button]:w-[22px] [&_button]:cursor-pointer [&_button]:place-items-center [&_button]:rounded-[7px] [&_button]:border-0 [&_button]:bg-transparent [&_button]:text-muted [&_button]:transition-[background,color] [&_button]:duration-150 hover:[&_button]:bg-[rgba(60,50,30,0.07)] hover:[&_button]:text-ink focus-visible:[&_button]:text-ink focus-visible:[&_button]:outline-none focus-visible:[&_button]:shadow-[0_0_0_3px_var(--accent-wash)] [&_svg]:h-[13px] [&_svg]:w-[13px] [&_svg]:fill-none [&_svg]:stroke-current [&_svg]:stroke-2 [&_svg]:[stroke-linecap:round]";

export const reportBody =
  "report-body box-border min-h-0 min-w-0 max-w-full flex-[1_1_auto] select-text overflow-x-hidden overflow-y-auto whitespace-normal break-words px-3.5 pb-4 pt-3 text-[12px] leading-[1.65] [overflow-wrap:anywhere] [scrollbar-width:thin] [&::-webkit-scrollbar]:w-1.5 [&::-webkit-scrollbar-thumb]:rounded-[3px] [&::-webkit-scrollbar-thumb]:bg-line [&_blockquote]:my-1.5 [&_blockquote]:[border-left:2px_solid_rgba(76,140,43,0.4)] [&_blockquote]:py-1 [&_blockquote]:pl-[9px] [&_blockquote]:text-muted [&_blockquote]:max-w-full [&_blockquote]:break-words [&_blockquote]:whitespace-normal [&_blockquote]:[overflow-wrap:anywhere] [&_h1]:mb-2 [&_h1]:max-w-full [&_h1]:break-words [&_h1]:text-[13.5px] [&_h1]:whitespace-normal [&_h1]:[overflow-wrap:anywhere] [&_h2]:my-[14px] [&_h2]:mb-[5px] [&_h2]:max-w-full [&_h2]:break-words [&_h2]:text-[11px] [&_h2]:tracking-[0.4px] [&_h2]:text-accent-ink [&_h2]:whitespace-normal [&_h2]:[overflow-wrap:anywhere] [&_h2:first-child]:mt-0 [&_li]:my-0.5 [&_li]:max-w-full [&_li]:break-words [&_li]:whitespace-normal [&_li]:[overflow-wrap:anywhere] [&_p]:mb-1 [&_p]:max-w-full [&_p]:break-words [&_p]:whitespace-normal [&_p]:[overflow-wrap:anywhere] [&_p+p]:mt-1 [&_strong]:font-semibold [&_ul]:my-0.5 [&_ul]:mb-1.5 [&_ul]:max-w-full [&_ul]:pl-4";

export const chatChrome =
  "chat-chrome flex h-touch flex-none items-center justify-between gap-s2 border-0 border-b border-solid border-line-soft bg-bg px-s3 min-[900px]:px-s4";

export const chatChromeStart = "chat-chrome-start flex min-w-0 flex-1 items-center gap-2";

export const chatChromeTitle =
  "chat-chrome-title min-w-0 overflow-hidden text-ellipsis whitespace-nowrap text-md font-semibold text-ink";

export const chatChromeEnd =
  "chat-chrome-end ml-auto flex flex-none items-center gap-1";

export const chromeIconBtn =
  "chrome-icon-btn grid h-touch w-touch flex-none cursor-pointer place-items-center rounded-[10px] border-0 bg-transparent text-muted no-underline transition-[color,background,transform] duration-[160ms] ease-[ease] hover:bg-accent-wash hover:text-ink active:scale-[0.96] focus-visible:text-ink focus-visible:outline-none focus-visible:shadow-focus motion-reduce:transition-none motion-reduce:active:scale-100 [&_svg]:h-4 [&_svg]:w-4 [&_svg]:fill-none [&_svg]:stroke-current [&_svg]:stroke-[1.75] [&_svg]:[stroke-linecap:round] [&_svg]:[stroke-linejoin:round]";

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
  "secondary-title m-0 text-lg font-[650] tracking-[-0.022em] text-ink";

export const secondaryDesc =
  "secondary-desc mt-1.5 mb-0 max-w-[42ch] text-[12px] leading-[1.5] text-muted max-[560px]:max-w-none max-[560px]:overflow-hidden max-[560px]:[display:-webkit-box] max-[560px]:[-webkit-box-orient:vertical] max-[560px]:[-webkit-line-clamp:2]";

export const secondaryChromeSpacer =
  "secondary-chrome-spacer h-px w-px justify-self-end";

export const settingsIndex = "settings-index gap-s5 px-0 pb-6 pt-1";

export const settingsIndexGrid =
  "settings-index-grid mx-auto grid w-full max-w-settings grid-cols-1 gap-s5";

export const settingsGroupLabel =
  "settings-group-label mx-1 mb-2.5 mt-0 text-[12px] font-[650] tracking-[0.02em] text-muted normal-case";

export const settingsIndexList =
  "settings-index-list m-0 list-none overflow-hidden rounded-xl border border-solid border-line bg-card p-0 shadow-[0_1px_2px_var(--line-soft),0_8px_24px_color-mix(in_srgb,var(--ink)_4%,transparent)] [&_li:last-child_.settings-index-row]:border-b-0";

export const settingsIndexRow =
  "settings-index-row flex min-h-touch items-center justify-between gap-s3 border-0 border-b border-solid border-line-soft px-s4 py-[15px] text-ink no-underline transition-[background,color] duration-[160ms] ease-[ease] hover:bg-[color-mix(in_srgb,var(--accent-wash)_70%,transparent)] active:bg-accent-wash focus-visible:bg-accent-wash focus-visible:outline-none focus-visible:shadow-[inset_0_0_0_2px_var(--accent)] motion-reduce:transition-none";

export const settingsIndexCopy =
  "settings-index-copy flex min-w-0 flex-col gap-1";

export const settingsIndexLabel =
  "settings-index-label text-[13.5px] font-[650] tracking-[-0.01em]";

export const settingsIndexBlurb =
  "settings-index-blurb overflow-hidden text-[12px] leading-[1.5] text-muted [display:-webkit-box] [-webkit-box-orient:vertical] [-webkit-line-clamp:2]";

export const settingsIndexMeta =
  "settings-index-meta flex max-w-[42%] flex-none items-center gap-2.5";

export const settingsIndexStatus =
  "settings-index-status max-w-[9.5rem] overflow-hidden text-ellipsis whitespace-nowrap rounded-pill border border-solid border-line-soft bg-bg-sunk px-2 py-0.5 text-right text-[11px] leading-[1.4] text-muted max-[560px]:max-w-[72px]";

export const settingsIndexChevron =
  "settings-index-chevron grid h-5 w-5 flex-none place-items-center text-faint transition-transform duration-[160ms] ease-[ease] group-hover:translate-x-px group-hover:text-muted motion-reduce:transition-none [&_svg]:h-3.5 [&_svg]:w-3.5 [&_svg]:fill-none [&_svg]:stroke-current [&_svg]:stroke-[1.8] [&_svg]:[stroke-linecap:round] [&_svg]:[stroke-linejoin:round]";

/** plan-settings-split：双栏壳 */
export const settingsWorkspace =
  "settings-workspace flex min-h-0 flex-1 overflow-hidden";

export const settingsNav =
  "settings-nav relative flex w-[184px] flex-none flex-col gap-1 overflow-y-auto border-0 border-r border-solid border-line-soft bg-[color-mix(in_srgb,var(--card)_28%,transparent)] px-2.5 pb-5 pt-3 max-[719px]:hidden";

export const settingsNavGroupLabel =
  "settings-nav-group-label relative z-[1] mx-2 mb-2 mt-0 text-[11px] font-[650] tracking-[0.04em] text-faint";

export const settingsNavItem =
  "settings-nav-item relative z-[1] flex min-h-10 w-full cursor-pointer items-center rounded-[10px] border-0 bg-transparent px-3 py-2 text-left text-[13px] tracking-[-0.01em] text-ink transition-colors duration-[160ms] ease-[cubic-bezier(0.23,1,0.32,1)] hover:text-accent-ink focus-visible:outline-none focus-visible:shadow-focus aria-[current=page]:font-[650] aria-[current=page]:text-accent-ink";

export const settingsChips =
  "settings-chips hidden flex-none gap-1.5 overflow-x-auto border-0 border-b border-solid border-line-soft px-3 py-2.5 max-[719px]:flex [scrollbar-width:none] [&::-webkit-scrollbar]:hidden";

export const settingsChip =
  "settings-chip flex-none cursor-pointer rounded-pill border border-solid border-line bg-card px-3 py-1.5 text-[12px] text-muted shadow-[0_1px_2px_var(--line-soft)] transition-[border-color,background,color] duration-160 hover:border-accent hover:text-accent-ink aria-[pressed=true]:border-[color-mix(in_srgb,var(--accent)_45%,var(--line))] aria-[pressed=true]:bg-accent-wash aria-[pressed=true]:font-semibold aria-[pressed=true]:text-accent-ink focus-visible:outline-none focus-visible:shadow-focus";

export const settingsMain =
  "settings-main flex h-full min-h-0 min-w-0 w-full flex-1 flex-col overflow-hidden";

export const settingsMainHead =
  "settings-main-head flex-none px-[22px] pb-2 pt-[16px]";

export const settingsMainKicker =
  "settings-main-kicker mb-1.5 text-[11px] font-[650] tracking-[0.03em] text-faint";

export const settingsMainTitle =
  "settings-main-title m-0 text-[20px] font-[650] leading-[1.25] tracking-[-0.028em] text-ink";

export const settingsMainBlurb =
  "settings-main-blurb mt-1.5 mb-0 max-w-[42ch] text-[12.5px] leading-[1.55] text-muted";

/** 静默页头：分区说明按需展开 */
export const settingsMainBlurbToggle =
  "settings-main-blurb-toggle mt-1.5 inline-flex cursor-pointer border-0 bg-transparent p-0 text-[11.5px] text-faint transition-colors duration-160 hover:text-muted focus-visible:outline-none focus-visible:shadow-focus";

/** L3 轻文字 Tab + 底边指示（非分段胶囊） */
export const settingsL3Tabs =
  "settings-l3-tabs relative mt-2.5 flex w-full max-w-full flex-wrap items-stretch gap-0 border-0 border-b border-solid border-line-soft bg-transparent p-0";

/** Skill / MCP 页头 tab：顶到标题槽，右侧留给搜索 */
export const settingsSkillTabs =
  "settings-l3-tabs relative mt-0 flex min-w-0 flex-1 flex-wrap items-stretch gap-0 border-0 border-b border-solid border-line-soft bg-transparent p-0";

export const settingsSkillHeadRow =
  "flex flex-col-reverse gap-2 min-[720px]:flex-row min-[720px]:items-end min-[720px]:gap-3";

export const settingsSkillSearch =
  "w-full min-[720px]:mb-1 min-[720px]:w-[200px] min-[720px]:flex-none";

export const settingsL3Tab =
  "settings-l3-tab relative z-0 cursor-pointer rounded-none border-0 bg-transparent px-3 pb-2.5 pt-2 text-[13px] tracking-[-0.01em] text-muted transition-colors duration-160 hover:text-ink aria-[selected=true]:font-[650] aria-[selected=true]:text-ink focus-visible:outline-none focus-visible:shadow-focus";

export const settingsL3Ink =
  "settings-l3-ink pointer-events-none absolute bottom-[-1px] left-0 z-[1] h-0.5 rounded-[1px] bg-accent opacity-0 transition-[transform,width,opacity] duration-[280ms] ease-[cubic-bezier(0.22,0.8,0.36,1)] motion-reduce:transition-none";

export const settingsMainBody =
  "settings-main-body flex h-full min-h-0 w-full flex-1 flex-col gap-s4 overflow-auto px-[22px] pb-6 pt-2";
