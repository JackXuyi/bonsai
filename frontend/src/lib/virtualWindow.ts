/** plan-mcp-parity v2 M3：轻量窗口虚拟化（无第三方表库）。 */

export const MCP_VIRTUALIZE_THRESHOLD = 40;

export interface VirtualWindow {
  virtualized: boolean;
  start: number;
  end: number;
  spacerTop: number;
  spacerBottom: number;
  totalHeight: number;
}

export function computeVirtualWindow(
  length: number,
  scrollTop: number,
  viewportHeight: number,
  rowHeight: number,
  overscan = 4,
  threshold = MCP_VIRTUALIZE_THRESHOLD,
): VirtualWindow {
  if (length < threshold) {
    return {
      virtualized: false,
      start: 0,
      end: length,
      spacerTop: 0,
      spacerBottom: 0,
      totalHeight: length * rowHeight,
    };
  }
  const start = Math.max(0, Math.floor(scrollTop / rowHeight) - overscan);
  const visible = Math.ceil(viewportHeight / rowHeight) + overscan * 2;
  const end = Math.min(length, start + visible);
  return {
    virtualized: true,
    start,
    end,
    spacerTop: start * rowHeight,
    spacerBottom: Math.max(0, (length - end) * rowHeight),
    totalHeight: length * rowHeight,
  };
}
