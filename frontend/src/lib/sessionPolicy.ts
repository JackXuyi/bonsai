/** 会话工作目录与工具预设的展示规则。权威校验在 Rust。 */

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
