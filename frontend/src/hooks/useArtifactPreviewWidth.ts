"use client";

// 产物预览栏宽度：拖拽改宽，localStorage 记住。
import { useCallback, useEffect, useRef, useState } from "react";
import { readLocalString, writeLocalString } from "@/lib/uiPersist";

export const ARTIFACT_PREVIEW_WIDTH_KEY = "bonsai.artifactPreviewWidth";
export const ARTIFACT_PREVIEW_DEFAULT_WIDTH = 380;
export const ARTIFACT_PREVIEW_MIN_WIDTH = 280;
export const ARTIFACT_PREVIEW_MAX_WIDTH = 720;
/** 给中间对话区留的最小宽度，避免预览拖得过宽。 */
const CHAT_RESERVE = 360;

export function clampArtifactPreviewWidth(n: number, windowWidth?: number): number {
  const maxByWindow =
    typeof windowWidth === "number"
      ? Math.max(ARTIFACT_PREVIEW_MIN_WIDTH, windowWidth - CHAT_RESERVE)
      : ARTIFACT_PREVIEW_MAX_WIDTH;
  const max = Math.min(ARTIFACT_PREVIEW_MAX_WIDTH, maxByWindow);
  return Math.max(ARTIFACT_PREVIEW_MIN_WIDTH, Math.min(max, Math.round(n)));
}

export function readArtifactPreviewWidth(): number {
  const raw = readLocalString(
    ARTIFACT_PREVIEW_WIDTH_KEY,
    String(ARTIFACT_PREVIEW_DEFAULT_WIDTH)
  );
  const n = Number.parseInt(raw, 10);
  return Number.isFinite(n) ? clampArtifactPreviewWidth(n) : ARTIFACT_PREVIEW_DEFAULT_WIDTH;
}

export function useArtifactPreviewWidth() {
  const [width, setWidth] = useState(ARTIFACT_PREVIEW_DEFAULT_WIDTH);
  const widthRef = useRef(width);
  widthRef.current = width;

  useEffect(() => {
    setWidth(readArtifactPreviewWidth());
  }, []);

  const startResize = useCallback((clientX: number) => {
    const startX = clientX;
    const startW = widthRef.current;
    const onMove = (ev: MouseEvent) => {
      const next = clampArtifactPreviewWidth(
        startW + (startX - ev.clientX),
        window.innerWidth
      );
      widthRef.current = next;
      setWidth(next);
    };
    const onUp = () => {
      document.documentElement.classList.remove("artifact-preview-resizing");
      window.removeEventListener("mousemove", onMove);
      window.removeEventListener("mouseup", onUp);
      writeLocalString(ARTIFACT_PREVIEW_WIDTH_KEY, String(widthRef.current));
    };
    document.documentElement.classList.add("artifact-preview-resizing");
    window.addEventListener("mousemove", onMove);
    window.addEventListener("mouseup", onUp);
  }, []);

  return { width, startResize };
}
