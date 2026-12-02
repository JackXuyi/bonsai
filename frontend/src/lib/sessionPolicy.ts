/** 会话工作目录与工具预设的展示规则。权威校验在 Rust。 */

export function showSessionAllow(tool: string): boolean {
  return tool !== "shell_exec";
}

export function presetChoices(): { id: "standard" | "read_only"; label: string }[] {
  return [
    { id: "standard", label: "标准" },
    { id: "read_only", label: "只读" },
  ];
}
