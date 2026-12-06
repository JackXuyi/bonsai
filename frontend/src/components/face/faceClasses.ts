// 脸/舞台周边布局 → Tailwind（plan-tailwind-migration M5）。
// 舞台尺寸、SVG 形态、ripple、chat-pet 仍留 face.css（D4）。

export const stageBleed =
  "stage-bleed relative mb-2 flex w-full flex-col items-stretch overflow-hidden border-0 bg-transparent p-0 shadow-none max-[560px]:shrink-0";

export const stageBleedHint =
  "stage-bleed-hint pointer-events-none absolute bottom-2.5 left-0 right-0 z-[1] m-0 px-3 text-center text-[10.5px] leading-[1.5] text-faint [text-shadow:0_1px_2px_rgba(255,255,255,0.85)]";

export const skinManage =
  "skin-manage mt-3.5 border-t border-dashed border-line pt-3";

export const skinManageHead =
  "skin-manage-head mb-2 flex items-center justify-between";

export const skinManageTitle =
  "skin-manage-title text-[13px] font-semibold";

export const skinSlotGrid =
  "skin-slot-grid flex flex-wrap gap-2";

export const skinSlot =
  "skin-slot relative flex w-[72px] flex-col items-center gap-1";

export const skinSlotImg =
  "skin-slot-img h-14 w-14 rounded-lg bg-[rgba(0,0,0,0.03)] object-contain";

export const skinSlotEmpty =
  "skin-slot-empty inline-flex h-14 w-14 items-center justify-center rounded-lg border border-dashed border-line text-[11px] opacity-55";
