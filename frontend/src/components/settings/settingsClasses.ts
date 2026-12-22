// 设置页语义 CSS → Tailwind（plan-tailwind-migration M2/M3）。
import { cn } from "@/lib/cn";

/** 与 Skill / MCP / 市场同一套：窄屏 1 列，900 两列，1200 三列 */
export const modelCardGrid =
  "model-card-grid m-0 grid list-none grid-cols-1 gap-3 p-0 min-[900px]:grid-cols-2 min-[1200px]:grid-cols-3";

export const modelCardShell =
  "flex h-full min-w-0 flex-col gap-2 rounded-[10px] border border-solid border-line bg-card px-3.5 py-3";

export const dlList = modelCardGrid;

export function dlRow(running: boolean): string {
  return cn(
    "dl-row",
    modelCardShell,
    running && "running border-accent bg-accent-wash",
  );
}

export const dlName =
  "dl-name m-0 min-w-0 flex-1 overflow-hidden text-ellipsis whitespace-nowrap text-[13.5px] font-[650] leading-[1.35] tracking-[-0.01em] text-ink";

export const dlMeta =
  "dl-meta m-0 min-h-[2.6em] overflow-hidden text-[12px] leading-[1.45] text-muted [display:-webkit-box] [-webkit-box-orient:vertical] [-webkit-line-clamp:2]";

export function dlBar(indeterminate: boolean): string {
  return cn(
    "dl-bar mt-0.5 h-[7px] overflow-hidden rounded-full bg-bg-sunk",
    indeterminate && "indeterminate",
  );
}

export function dlBarFill(indeterminate: boolean): string {
  return cn(
    "block h-full rounded-[inherit] bg-accent transition-[width] duration-300 ease-[ease]",
    indeterminate &&
      "w-[36%] animate-dl-indeterminate motion-reduce:animate-none motion-reduce:w-full motion-reduce:opacity-45",
  );
}

export const dlActions =
  "dl-actions mt-auto flex flex-wrap items-center justify-end gap-1.5";

export const dlPct =
  "dl-pct whitespace-nowrap text-[11px] leading-[1.35] text-muted tabular-nums";

export const moreToggle = "more-toggle col-span-full justify-self-start";

/** 旧 `.btn`：授权条 / 记忆动作等仍用原生 button。 */
export const settingsBtn =
  "btn flex-none cursor-pointer rounded-lg border border-solid border-line bg-card px-2.5 py-1 font-[inherit] text-[10.5px] text-accent-ink transition-[border-color,background] duration-[160ms] hover:border-[color-mix(in_srgb,var(--accent)_45%,var(--line))] hover:bg-accent-wash";

export const settingsBtnGhost =
  "btn-ghost cursor-pointer rounded-[7px] border-0 bg-transparent px-2 py-[3px] font-[inherit] text-[10px] text-muted hover:bg-[rgba(60,50,30,0.06)] hover:text-ink";

export const settingsBtnDanger =
  "btn-danger cursor-pointer rounded-lg border border-solid border-[rgba(179,85,46,0.4)] bg-[rgba(179,85,46,0.08)] px-2.5 py-1 font-[inherit] text-[10.5px] text-[#a04a28]";

export const cloudList = `clist ${modelCardGrid}`;

export function cloudCard(on: boolean): string {
  return cn(
    "ccard cursor-pointer transition-[border-color,background] duration-150 hover:border-accent focus-visible:outline-none focus-visible:shadow-focus",
    modelCardShell,
    on && "on border-accent bg-accent-wash",
  );
}

export const cloudCardHead =
  "ccard-head flex items-start justify-between gap-2";

export const cloudCardName =
  "ccard-name m-0 min-w-0 flex-1 overflow-hidden text-ellipsis whitespace-nowrap text-[13.5px] font-[650] leading-[1.35] tracking-[-0.01em] text-ink";

export const cloudCardActions =
  "ccard-actions flex flex-none items-center gap-0.5";

export const cloudCardMeta =
  "ccard-meta m-0 min-h-[2.6em] overflow-hidden break-all text-[12px] leading-[1.45] text-muted [display:-webkit-box] [-webkit-box-orient:vertical] [-webkit-line-clamp:2]";

export const cloudCardTags =
  "ccard-tags mt-auto flex flex-wrap gap-1";

export const cloudAdd = "cloud-add mt-2 self-start";

export const cloudPaneLead = "cloud-pane-lead my-2";

export const cloudPaneFoot = "cloud-pane-foot mt-2";

/** 云端表单 Field：hook `field` + 子控件密度。 */
export const settingsField =
  "field flex flex-col gap-[3px] [&_>span]:text-[9.5px] [&_>span]:text-faint [&_input]:w-full [&_input]:rounded-lg [&_input]:border [&_input]:border-solid [&_input]:border-line [&_input]:bg-white [&_input]:px-2 [&_input]:py-1.5 [&_input]:font-[inherit] [&_input]:text-[11.5px] [&_input]:text-ink [&_input:focus]:border-[rgba(76,140,43,0.55)] [&_input:focus]:outline-none [&_select]:w-full [&_select]:rounded-lg [&_select]:border [&_select]:border-solid [&_select]:border-line [&_select]:bg-white [&_select]:px-2 [&_select]:py-1.5 [&_select]:font-[inherit] [&_select]:text-[11.5px] [&_select]:text-ink [&_select:focus]:border-[rgba(76,140,43,0.55)] [&_select:focus]:outline-none";

export function testLine(kind: string): string {
  return cn(
    "test-line min-h-[14px] text-[10px] leading-[1.5] text-faint",
    kind === "ok" && "ok text-accent-ink",
    kind === "fail" && "fail text-[#a04a28]",
  );
}

export const testError = "test-error block text-[#a04a28]";

export const optinList =
  "optin-list mb-0 mt-1.5 list-disc pl-4 text-[10.5px] leading-[1.7] text-muted";

export const logTabs =
  "log-tabs mb-2 flex items-center gap-1";

export function logTabBtn(on: boolean): string {
  return cn(
    "cursor-pointer rounded-md border border-solid border-line bg-card px-2.5 py-[3px] font-[inherit] text-[11px] text-muted",
    on && "on bg-bg-sunk font-semibold text-ink",
  );
}

export const logTabsSpacer = "log-tabs-spacer flex-1";

export const logDirBtn = "log-dir-btn flex-none";

export const logBox =
  "logbox mb-2 break-all rounded-lg bg-[#2b2820] px-3 py-2.5 font-[ui-monospace,Menlo,monospace] text-[10.5px] leading-[1.7] text-[#cfc9b4]";

export const logEmpty = "log-empty text-[#8a8574]";

export function logLevel(level: string): string {
  return cn(
    level === "warn" && "lv-warn text-[#e0a34e]",
    level === "info" && "lv-info text-[#8fbf6a]",
    level === "error" && "lv-error text-[#e07a5f]",
  );
}

export const loopsHint = "loops-hint mb-2 mt-0";

export const loopsList =
  "loops-list mb-2.5 mt-0 flex list-none flex-col gap-1.5 p-0";

export function loopsItem(off: boolean): string {
  return cn(
    "flex items-baseline gap-2 rounded-md px-2 py-1.5 text-[12px]",
    off
      ? "off bg-[rgba(160,60,40,0.06)]"
      : "on bg-[rgba(60,50,30,0.04)]",
  );
}

export function loopsDot(ok: boolean): string {
  return cn(
    "loops-dot mt-1 h-2 w-2 flex-none rounded-full",
    ok ? "ok bg-[#5a9e6f]" : "bad bg-[#c45c4a]",
  );
}

export const loopsName =
  "loops-name min-w-[72px] flex-none font-semibold text-ink";

export const loopsId =
  "loops-id block text-[10px] font-normal text-muted";

export const loopsMeta =
  "loops-meta min-w-0 flex-1 break-words text-muted";

export const diagnosticsHint = "diagnostics-hint mb-2 mt-0";

export const diagnosticsList =
  "diagnostics-list mb-2.5 mt-0 flex list-none flex-col gap-1.5 p-0";

export const diagnosticsItem =
  "flex items-baseline gap-2 rounded-md bg-[rgba(160,60,40,0.06)] px-2 py-1.5 text-[12px]";

export const diagnosticsSource =
  "diagnostics-source min-w-[56px] flex-none font-semibold text-ink";

export const diagnosticsBody =
  "diagnostics-body flex min-w-0 flex-1 flex-col gap-0.5";

export const diagnosticsHintText = "diagnostics-hint-text text-ink";

export const diagnosticsMeta =
  "diagnostics-meta break-words text-[11px] text-muted";
