// 设置 / 工具操作图标：细线 SVG，与对话操作条同一套描边。
import type { ReactNode } from "react";
import { cn } from "@/lib/cn";

export type OpIconName =
  | "edit"
  | "trash"
  | "flask"
  | "eye"
  | "refresh"
  | "scan"
  | "import"
  | "export"
  | "plus"
  | "eraser";

const PATHS: Record<OpIconName, ReactNode> = {
  edit: (
    <>
      <path d="M12 20h9" />
      <path d="M16.5 3.5a2.1 2.1 0 0 1 3 3L7 19l-4 1 1-4Z" />
    </>
  ),
  trash: (
    <>
      <polyline points="3 6 5 6 21 6" />
      <path d="M19 6l-1 14a2 2 0 0 1-2 2H8a2 2 0 0 1-2-2L5 6" />
      <path d="M10 11v6" />
      <path d="M14 11v6" />
      <path d="M9 6V4h6v2" />
    </>
  ),
  flask: (
    <>
      <path d="M9 3h6" />
      <path d="M10 3v6.2L5.4 18.1A2 2 0 0 0 7.2 21h9.6a2 2 0 0 0 1.8-2.9L14 9.2V3" />
    </>
  ),
  eye: (
    <>
      <path d="M2 12s3.5-7 10-7 10 7 10 7-3.5 7-10 7S2 12 2 12Z" />
      <circle cx="12" cy="12" r="3" />
    </>
  ),
  refresh: (
    <>
      <polyline points="1 4 1 10 7 10" />
      <path d="M3.5 15a9 9 0 1 0 .7-5.3L1 10" />
    </>
  ),
  scan: (
    <>
      <path d="M4 8V6a2 2 0 0 1 2-2h2" />
      <path d="M16 4h2a2 2 0 0 1 2 2v2" />
      <path d="M20 16v2a2 2 0 0 1-2 2h-2" />
      <path d="M8 20H6a2 2 0 0 1-2-2v-2" />
      <circle cx="12" cy="12" r="3" />
    </>
  ),
  import: (
    <>
      <path d="M12 3v12" />
      <polyline points="8 11 12 15 16 11" />
      <path d="M5 19h14" />
    </>
  ),
  export: (
    <>
      <path d="M12 15V3" />
      <polyline points="8 7 12 3 16 7" />
      <path d="M5 19h14" />
    </>
  ),
  plus: (
    <>
      <line x1="12" y1="5" x2="12" y2="19" />
      <line x1="5" y1="12" x2="19" y2="12" />
    </>
  ),
  eraser: (
    <>
      <path d="M20 20H8.5L3 14.5 12.5 5 21 13.5 16 18.5" />
      <path d="M8.5 20 16 12.5" />
    </>
  ),
};

export function OpIcon({
  name,
  className,
}: {
  name: OpIconName;
  className?: string;
}) {
  return (
    <svg
      viewBox="0 0 24 24"
      aria-hidden="true"
      className={cn(
        "h-3.5 w-3.5 flex-none fill-none stroke-current stroke-[1.75] [stroke-linecap:round] [stroke-linejoin:round]",
        className
      )}
    >
      {PATHS[name]}
    </svg>
  );
}
