// Skill 弹窗壳 / 预览布局 / 预览 markdown → Tailwind（plan-tailwind-migration）。
import { cn } from "@/lib/cn";
import { nativeDialog } from "@/components/layout/chromeClasses";

export const skillDialog = cn(
  nativeDialog,
  "skill-dialog w-[min(540px,92vw)] max-h-[min(620px,84vh)] rounded-[15px]",
);

export const skillPreviewDialog = cn(
  nativeDialog,
  "skill-dialog skill-preview-dialog w-[min(720px,94vw)] max-h-[min(780px,90vh)] rounded-[15px]",
);

export const skillDialogBody =
  "dialog-body flex min-h-0 flex-col gap-2.5 overflow-y-auto px-4 pb-4 pt-3.5";

export const skillTabs =
  "skill-tabs flex gap-0.5 rounded-[10px] border border-solid border-line bg-bg-sunk p-[3px]";

export function skillTab(active: boolean): string {
  return cn(
    "skill-tab flex-1 cursor-pointer rounded-lg border-0 bg-transparent px-1 py-1.5 text-[12px] text-muted transition-[color,background,box-shadow] duration-150 hover:text-ink focus-visible:outline-none focus-visible:shadow-[0_0_0_3px_var(--accent-wash)]",
    active &&
      "bg-card font-semibold text-ink shadow-[0_1px_3px_rgba(40,36,24,0.12)]",
  );
}

export const skillNote =
  "skill-note rounded-[10px] border border-solid border-line bg-card px-2.5 py-2 text-[11.5px] leading-[1.65] text-muted [&_code]:rounded [&_code]:bg-bg-sunk [&_code]:px-[3px] [&_code]:text-[11px] [&_code]:text-ink [&_ul]:mb-0 [&_ul]:mt-1 [&_ul]:pl-4";

export const skillInputRow =
  "skill-input-row flex items-center gap-2 [&_>input]:min-w-0 [&_>input]:flex-1 [&_>button]:flex-none [&_>button]:whitespace-nowrap";

export const skillDialogFoot =
  "skill-dialog-foot flex items-center justify-end gap-2 pt-0.5 [&_button]:min-w-[88px]";

export const skillPreviewLoading = "skill-preview-loading m-0 p-4";

export const skillPreview =
  "skill-preview gap-[18px]";

export const skillPreviewHero =
  "skill-preview-hero flex flex-col gap-1";

export const skillPreviewTitle =
  "skill-preview-title m-0 text-[18px] font-[650] leading-[1.3] tracking-[-0.01em] text-ink";

export const skillPreviewId =
  "skill-preview-id m-0 text-[11.5px] text-faint [&_code]:rounded [&_code]:bg-bg-sunk [&_code]:px-[5px] [&_code]:py-px [&_code]:text-[11px] [&_code]:text-muted";

export const skillPreviewMeta =
  "skill-preview-meta m-0 grid grid-cols-2 overflow-hidden rounded-xl border border-solid border-line bg-card p-0";

export const skillPreviewMetaRow =
  "skill-preview-meta-row grid grid-cols-[52px_1fr] items-start gap-2.5 border-b border-solid border-line px-3 py-2.5 odd:border-r [&:nth-child(3)]:border-b-0 [&:nth-child(4)]:border-b-0";

export const skillPreviewMetaDesc =
  "skill-preview-meta-row skill-preview-meta-desc col-span-full grid grid-cols-[52px_1fr] items-start gap-2.5 border-t border-solid border-line border-r-0 border-b-0 px-3 py-2.5";

export const skillPreviewMetaDt =
  "m-0 text-[11px] font-semibold leading-[1.55] text-faint";

export const skillPreviewMetaDd =
  "m-0 break-words text-[12.5px] leading-[1.55] text-ink";

export const skillPreviewSection =
  "skill-preview-section flex flex-col gap-2";

export const skillPreviewSectionTitle =
  "skill-preview-section-title m-0 text-[11px] font-[650] uppercase tracking-[0.04em] text-faint";

/** 预览正文；`.md` 为 MarkdownText 外层，border 只写单边属性（preflight 关闭）。 */
export const skillPreviewDoc = cn(
  "skill-preview-doc rounded-xl border border-solid border-line bg-card px-3.5 py-3 text-[12.5px] leading-[1.6] text-ink",
  "[&_.md]:whitespace-normal [&_.md>:first-child]:mt-0 [&_.md>:last-child]:mb-0 [&_.md_p]:my-2 [&_.md_ul]:my-2 [&_.md_ul]:pl-5 [&_.md_ol]:my-2 [&_.md_ol]:pl-5 [&_.md_li]:my-[3px]",
  "[&_.md_h1]:mb-1.5 [&_.md_h1]:mt-3 [&_.md_h1]:text-[15px] [&_.md_h1]:font-[650] [&_.md_h1]:leading-[1.35] [&_.md_h2]:mb-1.5 [&_.md_h2]:mt-[14px] [&_.md_h2]:text-[13.5px] [&_.md_h2]:font-[650] [&_.md_h2]:leading-[1.35] [&_.md_h3]:mb-1 [&_.md_h3]:mt-2.5 [&_.md_h3]:text-[12.5px] [&_.md_h3]:font-semibold [&_.md_h4]:mb-1 [&_.md_h4]:mt-2.5 [&_.md_h4]:text-[12.5px] [&_.md_h4]:font-semibold",
  "[&_.md_code]:rounded [&_.md_code]:bg-bg-sunk [&_.md_code]:px-1 [&_.md_code]:py-px [&_.md_code]:text-[11.5px] [&_.md_pre]:my-2 [&_.md_pre]:overflow-x-auto [&_.md_pre]:rounded-[8px] [&_.md_pre]:bg-bg-sunk [&_.md_pre]:px-3 [&_.md_pre]:py-2.5 [&_.md_pre_code]:bg-transparent [&_.md_pre_code]:p-0",
  "[&_.md_blockquote]:my-2 [&_.md_blockquote]:pl-3 [&_.md_blockquote]:text-muted [&_.md_blockquote]:[border-left:2px_solid_var(--line)] [&_.md_a]:text-accent-ink [&_.md_a]:underline [&_.md_a]:underline-offset-2",
  "[&_.md_table]:my-2 [&_.md_table]:w-full [&_.md_table]:border-collapse [&_.md_table]:text-[12px] [&_.md_th]:border [&_.md_th]:border-solid [&_.md_th]:border-line [&_.md_th]:px-2 [&_.md_th]:py-1 [&_.md_th]:text-left [&_.md_td]:border [&_.md_td]:border-solid [&_.md_td]:border-line [&_.md_td]:px-2 [&_.md_td]:py-1 [&_.md_td]:text-left",
);
