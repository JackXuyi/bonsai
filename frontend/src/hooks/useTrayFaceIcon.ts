"use client";

// L7：FaceState 防抖推送托盘图标（仅 Tauri）。
import { useEffect, useRef } from "react";
import { inTauri } from "@/lib/tauriInvoke";
import { pushTrayFaceIcon } from "@/lib/trayFaceIcon";
import { useUiStore } from "@/lib/stores/uiStore";

const DEBOUNCE_MS = 400;

export function useTrayFaceIcon() {
  const faceState = useUiStore((s) => s.faceState);
  const seq = useRef(0);

  useEffect(() => {
    if (!inTauri) return;
    const my = ++seq.current;
    const t = window.setTimeout(() => {
      if (seq.current !== my) return;
      void pushTrayFaceIcon(faceState);
    }, DEBOUNCE_MS);
    return () => window.clearTimeout(t);
  }, [faceState]);
}
