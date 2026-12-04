"use client";

// L0–L3：渲染循环 + 交互；优先 GLB，失败回落占位网格。
import { useEffect, useRef, type RefObject } from "react";
import { Vector2 } from "three";
import type { Model3DCue } from "./mapping";
import { tryCreateGlbScene } from "./glbScene";
import {
  canCreateWebGL,
  createPlaceholderScene,
  makeRenderer,
} from "./placeholderScene";
import type { HitPart, Model3DAssetKind, Model3DSceneHandle } from "./sceneHandle";
import { applyStudioCamera, STUDIO } from "./studio";

const DRAG_THRESHOLD_PX = 6;
const YAW_LIMIT = Math.PI * 0.85;
const DEFAULT_YAW = STUDIO.defaultYaw;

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
  /** 递增时播 reset 微演（L2） */
  oneShotAt?: number;
  /** 场景资产就绪（glb / placeholder） */
  onAsset?: (kind: Model3DAssetKind) => void;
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

    let cancelled = false;
    let handle: Model3DSceneHandle | null = null;
    let yaw = DEFAULT_YAW;
    let yawTarget = DEFAULT_YAW;
    let dragging = false;
    let moved = false;
    let lastX = 0;
    let lastClickAt = 0;
    let lastOneShot = live.current.oneShotAt ?? 0;
    let raf = 0;
    const clock0 = performance.now();
    const stage = mode === "stage";

    const bindPointer = (h: Model3DSceneHandle) => {
      const onDown = (e: PointerEvent) => {
        if (e.button !== 0) return;
        dragging = stage;
        moved = false;
        lastX = e.clientX;
        if (stage) {
          h.setLookTarget(null);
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
        h.setLookTarget(ndc);
        h.setHover(h.pick(ndc));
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
          h.setHover(null);
          return;
        }

        if (wasDragging && moved) return;

        const ndc = ndcFromEvent(canvas, e);
        const part: HitPart | null = h.pick(ndc);
        if (part === "body") h.pulsePat();
        live.current.onPoke();
      };

      const onLeave = () => {
        if (!dragging) {
          h.setLookTarget(null);
          h.setHover(null);
        }
      };

      canvas.addEventListener("pointerdown", onDown);
      canvas.addEventListener("pointermove", onMove);
      canvas.addEventListener("pointerup", onUp);
      canvas.addEventListener("pointercancel", onUp);
      canvas.addEventListener("pointerleave", onLeave);

      return () => {
        canvas.removeEventListener("pointerdown", onDown);
        canvas.removeEventListener("pointermove", onMove);
        canvas.removeEventListener("pointerup", onUp);
        canvas.removeEventListener("pointercancel", onUp);
        canvas.removeEventListener("pointerleave", onLeave);
      };
    };

    let unbindPointer: (() => void) | undefined;

    const onResize = () => {
      if (!handle) return;
      const r = canvas.getBoundingClientRect();
      const nw = Math.max(1, Math.floor(r.width));
      const nh = Math.max(1, Math.floor(r.height));
      renderer.setSize(nw, nh, false);
      handle.camera.aspect = nw / nh;
      handle.camera.updateProjectionMatrix();
    };
    window.addEventListener("resize", onResize);

    const paint = () => {
      if (!document.hidden && handle) {
        const t = (performance.now() - clock0) / 1000;
        const { cue, dormant, oneShotAt = 0 } = live.current;
        if (oneShotAt > lastOneShot) {
          lastOneShot = oneShotAt;
          handle.pulseReset();
        }
        handle.setCue(cue, dormant);
        yaw += (yawTarget - yaw) * 0.14;
        handle.setYaw(yaw);
        handle.tick(t);
        renderer.render(handle.scene, handle.camera);
      }
      raf = requestAnimationFrame(paint);
    };

    void (async () => {
      let next: Model3DSceneHandle | null = null;
      try {
        next = await tryCreateGlbScene(w / h);
      } catch {
        next = null;
      }
      if (cancelled) {
        next?.dispose();
        return;
      }
      if (!next) {
        try {
          next = createPlaceholderScene(w / h);
        } catch {
          renderer.dispose();
          live.current.onFail();
          return;
        }
      }
      handle = next;
      applyStudioCamera(
        handle.camera,
        mode === "pet" ? STUDIO.camera.pet : STUDIO.camera.live,
      );
      handle.camera.aspect = w / h;
      handle.camera.updateProjectionMatrix();
      live.current.onAsset?.(handle.asset);
      unbindPointer = bindPointer(handle);
      raf = requestAnimationFrame(paint);
    })();

    return () => {
      cancelled = true;
      cancelAnimationFrame(raf);
      window.removeEventListener("resize", onResize);
      unbindPointer?.();
      handle?.dispose();
      renderer.dispose();
    };
  }, [canvasRef, enabled, mode]);
}
