// 会话抽屉样式（session-drawer.css 原值平移）。色板走 token；复杂响应式停靠用任意变体。
import { cn } from "@/lib/cn";

export function sessScrim(open: boolean): string {
  return cn(
    "fixed inset-0 z-30 border-0 bg-[rgba(20,24,34,0.22)] p-0 backdrop-blur-[2px] transition-opacity duration-[180ms] ease-[ease] motion-reduce:transition-none min-[840px]:hidden",
    open ? "pointer-events-auto opacity-100" : "pointer-events-none opacity-0"
  );
}

export function sessDrawer(open: boolean): string {
  return cn(
    "fixed bottom-0 left-0 top-0 z-[31] flex w-[252px] flex-col gap-2 overflow-y-auto border-0 border-r border-solid border-line bg-card px-2.5 pb-[14px] pt-3 shadow-[8px_0_24px_rgba(20,24,34,0.1)] [scrollbar-width:none] [&::-webkit-scrollbar]:hidden motion-reduce:transition-none",
    open
      ? "visible translate-x-0 transition-transform duration-200 ease-[ease]"
      : "invisible -translate-x-full transition-[transform,visibility] duration-200 ease-[ease] [transition-delay:0s,0.2s]",
    "min-[840px]:static min-[840px]:z-[1] min-[840px]:flex-none min-[840px]:translate-x-0 min-[840px]:bg-[color-mix(in_srgb,var(--card)_68%,var(--bg))] min-[840px]:shadow-none min-[840px]:transition-[width,padding,opacity,visibility] min-[840px]:duration-200 min-[840px]:ease-[ease]",
    open
      ? "min-[840px]:pointer-events-auto min-[840px]:w-[252px] min-[840px]:overflow-y-auto min-[840px]:border-line-soft min-[840px]:px-2.5 min-[840px]:pb-[14px] min-[840px]:pt-3 min-[840px]:opacity-100 min-[840px]:[border-right-width:1px]"
      : "min-[840px]:pointer-events-none min-[840px]:w-0 min-[840px]:overflow-hidden min-[840px]:border-r-0 min-[840px]:p-0 min-[840px]:opacity-0 min-[840px]:[transition-delay:0s,0s,0s,0.2s]"
  );
}

export const sessHead = "flex items-baseline justify-between px-1 py-0.5";

export const sessHeadTitle = "text-[12.5px] font-[650] text-ink";

export const sessHeadCount = "text-[10.5px] tabular-nums text-faint";

export const sessNew =
  "flex-none cursor-pointer rounded-[10px] border border-solid border-line bg-card px-0 py-[7px] font-[inherit] text-[12px] font-medium text-ink transition-[color,border-color,background] duration-[160ms] ease-[ease] hover:enabled:border-accent hover:enabled:bg-accent-wash hover:enabled:text-accent-ink disabled:cursor-default disabled:opacity-50 motion-reduce:transition-none";

export const sessList = "flex flex-none flex-col gap-0.5";

export const sessEmpty = "px-1.5 py-2.5 text-[11px] leading-relaxed text-faint";

export function sessRow(current: boolean): string {
  return cn(
    "group relative flex items-center rounded-[10px] border-0 border-l-2 border-solid border-transparent transition-colors duration-[140ms] ease-[ease] hover:bg-bg-sunk motion-reduce:transition-none",
    current && "border-l-accent bg-accent-wash"
  );
}

export const sessMain =
  "flex min-w-0 flex-1 cursor-pointer flex-col gap-0.5 border-0 bg-transparent py-[7px] pl-[9px] pr-1 text-left font-[inherit] disabled:cursor-default";

export function sessRowTitle(current: boolean): string {
  return cn(
    "flex min-w-0 items-center gap-1.5 text-[12px] text-ink",
    current && "font-semibold text-accent-ink"
  );
}

export const sessRowTitleText =
  "min-w-0 overflow-hidden text-ellipsis whitespace-nowrap";

export const sessRowMark =
  "flex-none text-[10px] font-medium text-accent-ink opacity-[0.85]";

export const sessRowMeta = "text-[10px] tabular-nums text-faint";

export function sessMore(menuOpen: boolean, current: boolean): string {
  return cn(
    "mr-1 grid h-[22px] w-[22px] flex-none cursor-pointer place-items-center rounded-sm border-0 bg-transparent text-faint opacity-0 transition-[opacity,color] duration-[160ms] ease-[ease] hover:text-ink focus-visible:opacity-100 group-hover:opacity-100 motion-reduce:transition-none",
    (menuOpen || current) && "opacity-100"
  );
}

export const sessMoreSvg = "h-[13px] w-[13px] fill-current";

export const sessMenu =
  "absolute right-1 top-full z-10 min-w-[114px] rounded-[10px] border border-solid border-line bg-card p-1 shadow-2";

export const sessMenuBtn =
  "block w-full cursor-pointer rounded-[7px] border-0 bg-transparent px-[9px] py-1.5 text-left font-[inherit] text-[11.5px] text-ink hover:bg-accent-wash";

export const sessMenuBtnDanger = cn(sessMenuBtn, "text-danger");

export const sessMenuNote = "px-2 py-[5px] text-[10.5px] leading-normal text-faint";

export const sessEdit =
  "mx-1.5 my-1 min-w-0 flex-1 select-text rounded-md border border-solid border-accent bg-bg px-[7px] py-[5px] font-[inherit] text-[12px] text-ink outline-none";

export const sessArch =
  "mt-1 flex-none border-0 border-t border-solid border-line-soft pt-1.5 [&_summary]:cursor-pointer [&_summary]:list-none [&_summary]:px-1.5 [&_summary]:py-1 [&_summary]:text-[11px] [&_summary]:text-faint [&_summary::-webkit-details-marker]:hidden [&[open]>summary]:text-muted";

export const sessHint = "flex-none px-1.5 pb-0 pt-1 text-[10.5px] text-warn";

export const sessArtifacts =
  "mt-2.5 flex-none border-0 border-t border-solid border-line px-1.5 pb-1 pt-2";

export const sessArtifactsTitle = "mb-1.5 mt-0 text-[11px] text-muted";

export const sessArtifactsEmpty = "m-0 text-[11.5px] text-muted";

export const sessArtifactsList = "m-0 flex list-none flex-col gap-1 p-0";

export const sessArtifactsRow =
  "flex items-center justify-between gap-1.5 text-[12px]";

export const sessArtifactsPath =
  "min-w-0 flex-1 overflow-hidden text-ellipsis whitespace-nowrap text-ink";

export const sessArtifactsActions =
  "flex flex-none gap-0.5 [&_button]:m-0 [&_button]:cursor-pointer [&_button]:rounded-sm [&_button]:border-0 [&_button]:bg-transparent [&_button]:px-1.5 [&_button]:py-px [&_button]:font-[inherit] [&_button]:text-[11px] [&_button]:text-muted [&_button:hover]:text-ink";
