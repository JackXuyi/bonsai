"use client";

import {
  useCallback,
  useLayoutEffect,
  useRef,
  useState,
  type ReactNode,
} from "react";
import {
  computeVirtualWindow,
  MCP_VIRTUALIZE_THRESHOLD,
} from "@/lib/virtualWindow";
import { cn } from "@/lib/cn";

export interface VirtualListProps<T> {
  items: T[];
  estimateHeight: number;
  renderItem: (item: T, index: number) => ReactNode;
  getKey: (item: T, index: number) => string;
  className?: string;
  itemClassName?: string;
  maxHeight?: number;
  /**
   * false：不设限高、不自带 overflow（交给外层如设置右栏），且不做窗口虚拟化。
   * 默认 true，保持对话内嵌列表的内滚动。
   */
  scrollable?: boolean;
  threshold?: number;
  "data-testid"?: string;
}

/** 超阈值滚动窗口；低于阈值原样渲染全部。 */
export function VirtualList<T>({
  items,
  estimateHeight,
  renderItem,
  getKey,
  className,
  itemClassName,
  maxHeight = 480,
  scrollable = true,
  threshold = MCP_VIRTUALIZE_THRESHOLD,
  "data-testid": testId,
}: VirtualListProps<T>) {
  const scrollerRef = useRef<HTMLDivElement>(null);
  const [scrollTop, setScrollTop] = useState(0);
  const [viewport, setViewport] = useState(maxHeight);

  useLayoutEffect(() => {
    if (!scrollable) return;
    const el = scrollerRef.current;
    if (!el) return;
    const sync = () => setViewport(el.clientHeight || maxHeight);
    sync();
    if (typeof ResizeObserver === "undefined") return;
    const ro = new ResizeObserver(sync);
    ro.observe(el);
    return () => ro.disconnect();
  }, [maxHeight, items.length, scrollable]);

  const onScroll = useCallback(() => {
    const el = scrollerRef.current;
    if (!el) return;
    setScrollTop(el.scrollTop);
  }, []);

  if (!scrollable) {
    return (
      <div className={className} data-testid={testId} data-virtualized="0">
        {items.map((item, index) => (
          <div
            key={getKey(item, index)}
            className={itemClassName}
            data-virtual-index={index}
          >
            {renderItem(item, index)}
          </div>
        ))}
      </div>
    );
  }

  const win = computeVirtualWindow(
    items.length,
    scrollTop,
    viewport,
    estimateHeight,
    4,
    threshold,
  );
  const slice = items.slice(win.start, win.end);

  return (
    <div
      ref={scrollerRef}
      className={cn("overflow-auto", className)}
      style={{ maxHeight }}
      onScroll={onScroll}
      data-testid={testId}
      data-virtualized={win.virtualized ? "1" : "0"}
    >
      <div style={{ height: win.virtualized ? win.totalHeight : undefined }}>
        {win.virtualized ? <div style={{ height: win.spacerTop }} /> : null}
        {slice.map((item, i) => {
          const index = win.start + i;
          return (
            <div
              key={getKey(item, index)}
              className={itemClassName}
              data-virtual-index={index}
            >
              {renderItem(item, index)}
            </div>
          );
        })}
        {win.virtualized ? <div style={{ height: win.spacerBottom }} /> : null}
      </div>
    </div>
  );
}
