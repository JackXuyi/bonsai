// 脸尺寸 / hover / 皮肤图 / 位图 / 舞台壳 / canvas / ripple → Tailwind（plan-tailwind-migration M5）。
import { cn } from "@/lib/cn";

export type FaceSize = "xs" | "msg" | "sm" | "md" | "lg";

const FACE_SIZE: Record<FaceSize, string> = {
  xs: "face-xs h-7 w-7 overflow-hidden rounded-lg border border-solid border-line bg-card box-border hover:scale-[1.04] [&_img]:object-contain [&_img[data-frame='1']]:![transform:none]",
  msg: "face-msg h-11 w-11 overflow-hidden rounded-full border border-solid border-line bg-card box-border [&_img]:h-full [&_img]:w-full [&_img]:object-cover",
  sm: "face-sm h-[52px] w-[52px] overflow-hidden rounded-[10px] bg-card",
  md: "face-md box-border h-24 w-24 overflow-hidden rounded-2xl border-0 bg-transparent shadow-none hover:scale-[1.03] [&_img]:object-contain [&_img]:p-0",
  lg: "face-lg box-border h-32 w-32 overflow-hidden rounded-[18px] border-0 bg-transparent [&_img]:object-contain [&_img]:p-0",
};

export function pokeFaceClass(
  size: FaceSize,
  poked: boolean,
  extra?: string,
): string {
  return cn(
    "face relative aspect-square flex-none cursor-pointer border-0 bg-transparent p-0 transition-[width,height,transform] duration-[260ms] ease-[ease] hover:-translate-y-px active:scale-[0.97] [-webkit-tap-highlight-color:transparent] before:content-none",
    "[&_img]:relative [&_img]:box-border [&_img]:block [&_img]:h-full [&_img]:w-full [&_img]:object-contain [&_img]:object-center [&_img]:[transition:filter_0.5s_ease,transform_0.35s_ease] [&_img[data-frame='1']]:[transform:translateY(-3px)]",
    "[&_img[data-dormant='true']]:[filter:grayscale(0.55)_opacity(0.86)]",
    FACE_SIZE[size],
    poked && "poked",
    extra,
  );
}

export function faceBitmapClass(
  size: "xs" | "msg",
  extra?: string,
): string {
  return cn(
    "face-bitmap pointer-events-none box-border block select-none border border-solid border-line bg-card object-cover",
    size === "xs" && "face-bitmap-xs h-7 w-7 rounded-lg object-contain",
    size === "msg" && "face-bitmap-msg h-11 w-11 rounded-full",
    extra,
  );
}

export function model3dStageClass(
  size: "md" | "lg",
  fallback: boolean,
  extra?: string,
): string {
  return cn(
    "model3d-stage flex w-full items-center justify-center",
    "[&[data-dormant='true']_.model3d-canvas]:[filter:grayscale(0.55)_opacity(0.86)]",
    size === "md" ? "model3d-stage-md" : "model3d-stage-lg",
    fallback && "model3d-fallback",
    extra,
  );
}

/** 3D canvas 尺寸（原 face.css model3d-stage-*）。 */
export function model3dCanvasClass(size: "md" | "lg"): string {
  return cn(
    "model3d-canvas touch-none bg-transparent",
    size === "lg" &&
      "h-[min(36vh,340px)] min-h-[280px] w-full cursor-grab rounded-none active:cursor-grabbing max-[560px]:min-h-[220px] max-[560px]:h-[min(32vh,280px)]",
    size === "md" && "h-24 w-24 rounded-2xl",
  );
}

/** PNG 回落与 3D 同高；hint 走文档流，避免绝对定位盖住脚部。 */
export const stageBleed =
  "stage-bleed relative mb-3 flex w-full min-h-[min(36vh,320px)] flex-col items-center justify-center gap-3 overflow-visible border-0 bg-transparent p-0 shadow-none max-[560px]:min-h-[240px] max-[560px]:shrink-0 [&_.model3d-stage-lg_.face-lg]:h-[min(220px,56vw)] [&_.model3d-stage-lg_.face-lg]:w-[min(220px,56vw)] [&_.model3d-stage-lg_.face-lg]:overflow-visible [&_.model3d-stage-lg_.face-lg]:rounded-none [&_.model3d-stage-lg_.face-lg]:p-0";

export const stageBleedHint =
  "stage-bleed-hint pointer-events-none relative z-[1] m-0 max-w-[36ch] px-3 text-center text-[10.5px] leading-[1.5] text-faint";

/** 与皮肤列表的分隔。preflight 关闭时只写单边，避免 border-t + border-dashed 把其余三边留成 UA medium 虚线。 */
export const skinManage =
  "skin-manage mt-3.5 pt-3 [border-top:1px_solid_var(--line)]";

export const skinManageHead =
  "skin-manage-head mb-2 flex items-center justify-between";

export const skinManageTitle =
  "skin-manage-title text-[13px] font-semibold";

export const skinSlotGrid = "skin-slot-grid flex flex-wrap gap-2";

export const skinSlot =
  "skin-slot relative flex w-[72px] flex-col items-center gap-1";

export const skinSlotImg =
  "skin-slot-img h-14 w-14 rounded-lg bg-[rgba(0,0,0,0.03)] object-contain";

export const skinSlotEmpty =
  "skin-slot-empty inline-flex h-14 w-14 items-center justify-center rounded-lg border border-dashed border-line text-[11px] opacity-55";

/** 空态大舞台：覆盖 lg / model3d-canvas 尺寸（原 empty-face 嵌套 CSS）。 */
export const emptyFace =
  "empty-face mb-s2 flex flex-col items-center [&_.empty-model3d.model3d-stage-lg_.model3d-canvas]:h-[min(210px,56vw)] [&_.empty-model3d.model3d-stage-lg_.model3d-canvas]:min-h-0 [&_.empty-model3d.model3d-stage-lg_.model3d-canvas]:w-[min(210px,56vw)] [&_.empty-model3d.model3d-stage-lg_.model3d-canvas]:rounded-[24px] [&_.face-lg]:h-[124px] [&_.face-lg]:w-[124px] [&_.face-lg]:border-0 [&_.face-lg]:bg-transparent [&_.face-lg]:shadow-none [&_.face-lg_img]:p-0";

/** 点击波纹；动画由 poked 时挂 animate-ripple。 */
export function faceRipple(poked: boolean): string {
  return cn(
    "ripple pointer-events-none absolute inset-0 rounded-[inherit] opacity-0 bg-[radial-gradient(circle,rgba(77,107,254,0.28),transparent_68%)]",
    poked && "animate-ripple",
  );
}
