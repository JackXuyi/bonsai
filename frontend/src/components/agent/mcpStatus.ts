import type { BadgeTone } from "@/components/ui/Badge";
import type { McpConnStatus } from "@/lib/types";

/** 统一文案：目录「未安装 / 未启用」+ 本机「就绪 / 异常 / 连接中…」 */
export function mcpStatusLabel(s: McpConnStatus | string | undefined): string {
  switch (s) {
    case "connecting":
      return "连接中";
    case "ready":
      return "就绪";
    case "degraded":
      return "降级";
    case "error":
      return "异常";
    case "disconnected":
    default:
      return "未连接";
  }
}

/** 行级：停用优先显示「未启用」（与目录态对齐）。 */
export function mcpRowStatusLabel(
  status: McpConnStatus | string | undefined,
  enabled: boolean,
): string {
  if (!enabled) return "未启用";
  return mcpStatusLabel(status);
}

export function mcpStatusTone(s: McpConnStatus | string | undefined): BadgeTone {
  switch (s) {
    case "ready":
      return "ok";
    case "connecting":
      return "accent";
    case "degraded":
      return "warn";
    case "error":
      return "danger";
    default:
      return "neutral";
  }
}

export function mcpRowStatusTone(
  status: McpConnStatus | string | undefined,
  enabled: boolean,
): BadgeTone {
  if (!enabled) return "neutral";
  return mcpStatusTone(status);
}

/** 工具缓存时间：行内一排短展示。 */
export function formatMcpCacheAt(iso: string | null | undefined): string | null {
  if (!iso) return null;
  const d = new Date(iso);
  if (Number.isNaN(d.getTime())) return iso.slice(0, 16);
  const mm = String(d.getMonth() + 1).padStart(2, "0");
  const dd = String(d.getDate()).padStart(2, "0");
  const hh = String(d.getHours()).padStart(2, "0");
  const mi = String(d.getMinutes()).padStart(2, "0");
  return `${mm}-${dd} ${hh}:${mi}`;
}
