/** 跨页高频文案类（原 .hint-line / .card-title / .model-error / .tag）。 */
/** 含 hook 类名，供 AgentRowMain 等父级截断长描述 */
export const hintLine =
  "hint-line text-xs leading-relaxed text-muted";
export const cardTitle = "m-0 text-[13px] font-semibold text-ink";
export const cardSub = "m-0 mt-px text-[11px] text-muted";
export const modelError =
  "text-xs text-[#b3552e] bg-[rgba(179,85,46,0.08)] rounded-[7px] px-2 py-1.5";
export const sectionLabel =
  "mt-2 mb-1 text-[11px] font-medium tracking-[0.3px] text-muted";

const tagBase =
  "text-[10px] leading-none px-1.5 py-0.5 rounded-pill whitespace-nowrap";
export const tagOk = `${tagBase} text-accent-ink bg-accent-wash`;
export const tagWarn = `${tagBase} text-[#8a5a1e] bg-[rgba(224,165,60,0.16)]`;
export const tagRam = `${tagBase} text-muted bg-[rgba(60,50,30,0.06)]`;
