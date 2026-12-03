/** plan_confirm argsSummary → 目标与步骤（plan-task-delivery M3）。 */

export interface PlanConfirmPreview {
  goal: string;
  steps: string[];
  stepCount: number;
}

/** 解析 `format_args_summary("plan_confirm", …)` 的多行摘要。 */
export function parsePlanConfirmSummary(raw: string): PlanConfirmPreview {
  const lines = raw
    .split("\n")
    .map((l) => l.trim())
    .filter(Boolean);
  let goal = "";
  let stepCount = 0;
  const steps: string[] = [];
  for (const line of lines) {
    if (line.startsWith("目标：")) {
      goal = line.slice("目标：".length).trim();
      continue;
    }
    if (line.startsWith("步数：")) {
      const n = Number.parseInt(line.slice("步数：".length).trim(), 10);
      if (!Number.isNaN(n)) stepCount = n;
      continue;
    }
    const m = /^(\d+)\.\s*(.+)$/.exec(line);
    if (m) {
      steps.push(m[2].trim());
    }
  }
  return {
    goal: goal || "（未命名计划）",
    steps,
    stepCount: stepCount || steps.length,
  };
}
