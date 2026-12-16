/** 会话工作目录与工具预设 / 运行模式的展示规则。权威校验在 Rust。 */

export type RunMode = "ask" | "plan" | "do";

export function showSessionAllow(tool: string): boolean {
  // shell / 计划确认不进「本会话允许」——每次仍要显式点头。
  return tool !== "shell_exec" && tool !== "plan_confirm";
}

export function presetChoices(): { id: "standard" | "read_only"; label: string }[] {
  return [
    { id: "standard", label: "标准" },
    { id: "read_only", label: "只读" },
  ];
}

export function runModeChoices(): { id: RunMode; label: string; hint: string }[] {
  return [
    { id: "ask", label: "问", hint: "只读问答，不改文件" },
    { id: "plan", label: "想", hint: "先出计划，确认后再干" },
    { id: "do", label: "做", hint: "可改文件/日历等（需批准）" },
  ];
}

/** 本地诚实条 CTA：`DialogueOutcome.cta === "switch_cloud_do"` */
export const CTA_SWITCH_CLOUD_DO = "switch_cloud_do" as const;

export function normalizeRunMode(raw?: string | null): RunMode {
  if (raw === "ask" || raw === "plan" || raw === "do") return raw;
  return "do";
}
