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
  threshold = MCP_VIRTUALIZE_THRESHOLD,
  "data-testid": testId,
}: VirtualListProps<T>) {
  const scrollerRef = useRef<HTMLDivElement>(null);
  const [scrollTop, setScrollTop] = useState(0);
  const [viewport, setViewport] = useState(maxHeight);

  useLayoutEffect(() => {
    const el = scrollerRef.current;
    if (!el) return;
    const sync = () => setViewport(el.clientHeight || maxHeight);
    sync();
    if (typeof ResizeObserver === "undefined") return;
    const ro = new ResizeObserver(sync);
    ro.observe(el);
    return () => ro.disconnect();
  }, [maxHeight, items.length]);

  const onScroll = useCallback(() => {
    const el = scrollerRef.current;
    if (!el) return;
    setScrollTop(el.scrollTop);
  }, []);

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
