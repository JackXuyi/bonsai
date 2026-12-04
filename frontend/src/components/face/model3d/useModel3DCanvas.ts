"use client";

// L0/L1：渲染循环 + 拖转 / lookAt / raycast hit / 双击回正。
import { useEffect, useRef, type RefObject } from "react";
import { Vector2 } from "three";
import type { Model3DCue } from "./mapping";
import {
  canCreateWebGL,
  createPlaceholderScene,
  makeRenderer,
  type HitPart,
} from "./placeholderScene";

const DRAG_THRESHOLD_PX = 6;
const YAW_LIMIT = Math.PI * 0.85;
const DEFAULT_YAW = 0.25;

export type Model3DInteractMode = "stage" | "pet";

export interface UseModel3DCanvasOpts {
  cue: Model3DCue;
  dormant: boolean;
  onPoke: () => void;
  onFail: () => void;
  /** false 时不占 WebGL（回落 UI 已展示） */
  enabled?: boolean;
  /** stage=全交互；pet=仅点击（L5） */
  mode?: Model3DInteractMode;
}

function ndcFromEvent(canvas: HTMLCanvasElement, e: PointerEvent): Vector2 {
  const r = canvas.getBoundingClientRect();
  const x = ((e.clientX - r.left) / Math.max(r.width, 1)) * 2 - 1;
  const y = -(((e.clientY - r.top) / Math.max(r.height, 1)) * 2 - 1);
  return new Vector2(x, y);
}

export function useModel3DCanvas(
  canvasRef: RefObject<HTMLCanvasElement | null>,
  opts: UseModel3DCanvasOpts,
) {
  const live = useRef(opts);
  live.current = opts;
  const enabled = opts.enabled !== false;
  const mode = opts.mode ?? "stage";

  useEffect(() => {
    if (!enabled) return;

    const canvas = canvasRef.current;
    if (!canvas || !canCreateWebGL()) {
      live.current.onFail();
      return;
    }

    const renderer = makeRenderer(canvas);
    if (!renderer) {
      live.current.onFail();
      return;
    }

    const rect = canvas.getBoundingClientRect();
    const w = Math.max(1, Math.floor(rect.width));
    const h = Math.max(1, Math.floor(rect.height));
    renderer.setSize(w, h, false);

    let handle;
    try {
      handle = createPlaceholderScene(w / h);
    } catch {
      renderer.dispose();
      live.current.onFail();
      return;
    }

    let yaw = DEFAULT_YAW;
    let yawTarget = DEFAULT_YAW;
    let dragging = false;
    let moved = false;
    let lastX = 0;
    let lastClickAt = 0;
    let raf = 0;
    const clock0 = performance.now();
    const stage = mode === "stage";

    const paint = () => {
      if (!document.hidden) {
        const t = (performance.now() - clock0) / 1000;
        const { cue, dormant } = live.current;
        handle.setCue(cue, dormant);
        // 双击回正缓动
        yaw += (yawTarget - yaw) * 0.14;
        handle.setYaw(yaw);
        handle.tick(t);
        renderer.render(handle.scene, handle.camera);
      }
      raf = requestAnimationFrame(paint);
    };
    raf = requestAnimationFrame(paint);

    const onDown = (e: PointerEvent) => {
      if (e.button !== 0) return;
      dragging = stage;
      moved = false;
      lastX = e.clientX;
      if (stage) {
        handle.setLookTarget(null);
        canvas.setPointerCapture(e.pointerId);
      }
    };

    const onMove = (e: PointerEvent) => {
      if (stage && dragging) {
        const dx = e.clientX - lastX;
        if (Math.abs(dx) > DRAG_THRESHOLD_PX) moved = true;
        lastX = e.clientX;
        yaw = Math.max(-YAW_LIMIT, Math.min(YAW_LIMIT, yaw + dx * 0.01));
        yawTarget = yaw;
        return;
      }
      if (!stage || dragging) return;
      const ndc = ndcFromEvent(canvas, e);
      handle.setLookTarget(ndc);
      const part = handle.pick(ndc);
      handle.setHover(part);
    };

    const onUp = (e: PointerEvent) => {
      if (e.button !== 0 && e.type !== "pointercancel") return;
      const wasDragging = dragging;
      dragging = false;
      try {
        canvas.releasePointerCapture(e.pointerId);
      } catch {
        /* ignore */
      }

      const now = performance.now();
      const isDbl = stage && now - lastClickAt < 320;
      lastClickAt = now;

      if (stage && isDbl && !moved) {
        yawTarget = DEFAULT_YAW;
        handle.setHover(null);
        return;
      }

      if (wasDragging && moved) return;

      const ndc = ndcFromEvent(canvas, e);
      const part: HitPart | null = handle.pick(ndc);
      if (part === "body") handle.pulsePat();
      live.current.onPoke();
    };

    const onLeave = () => {
      if (!dragging) {
        handle.setLookTarget(null);
        handle.setHover(null);
      }
    };

    canvas.addEventListener("pointerdown", onDown);
    canvas.addEventListener("pointermove", onMove);
    canvas.addEventListener("pointerup", onUp);
    canvas.addEventListener("pointercancel", onUp);
    canvas.addEventListener("pointerleave", onLeave);

    const onResize = () => {
      const r = canvas.getBoundingClientRect();
      const nw = Math.max(1, Math.floor(r.width));
      const nh = Math.max(1, Math.floor(r.height));
      renderer.setSize(nw, nh, false);
      handle.camera.aspect = nw / nh;
      handle.camera.updateProjectionMatrix();
    };
    window.addEventListener("resize", onResize);

    return () => {
      cancelAnimationFrame(raf);
      window.removeEventListener("resize", onResize);
      canvas.removeEventListener("pointerdown", onDown);
      canvas.removeEventListener("pointermove", onMove);
      canvas.removeEventListener("pointerup", onUp);
      canvas.removeEventListener("pointercancel", onUp);
      canvas.removeEventListener("pointerleave", onLeave);
      handle.dispose();
      renderer.dispose();
    };
  }, [canvasRef, enabled, mode]);
}
