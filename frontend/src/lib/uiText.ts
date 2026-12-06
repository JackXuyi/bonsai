/** 跨页高频文案类（原 .hint-line / .card-title / .model-error / .tag）。 */
/** 含 hook 类名 hint-line，供 AgentRowMain 截断直接子描述。 */
export const hintLine =
  "hint-line text-[10.5px] leading-relaxed text-faint";
/** 全站卡壳；保留 hook `card` 供 settings-panel 压平。 */
export const uiCard =
  "card flex flex-none flex-col gap-[7px] rounded-xl border border-solid border-line bg-card px-2.5 py-[9px]";
export const cardTitle = "m-0 text-[11.5px] font-semibold text-ink";
export const cardSub = "m-0 mt-px text-[9.5px] text-faint";
export const modelError =
  "text-[10.5px] text-[#b3552e] bg-[rgba(179,85,46,0.08)] rounded-[7px] px-2 py-[5px]";
export const sectionLabel =
  "mt-0.5 text-[9.5px] tracking-[0.4px] text-faint";

const tagBase =
  "text-[10px] leading-none px-1.5 py-0.5 rounded-pill whitespace-nowrap";
export const tagOk = `${tagBase} text-accent-ink bg-accent-wash`;
export const tagWarn = `${tagBase} text-[#8a5a1e] bg-[rgba(224,165,60,0.16)]`;
export const tagRam = `${tagBase} text-muted bg-[rgba(60,50,30,0.06)]`;
