"use client";

/* eslint-disable @next/next/no-img-element -- 烘焙 dataURL / 本地皮肤槽，固定尺寸。 */

// L6：消息 / 顶栏只读烘焙帧；无 WebGL、无 poke。
import { useEffect, useState } from "react";
import type { FaceState } from "@/lib/types";
import { faceBitmapClass } from "../faceClasses";
import { ensureBakeFrames, getBakeFrame } from "./frameCache";

export interface FaceBitmapProps {
  state: FaceState;
  size: "xs" | "msg";
  className?: string;
  alt?: string;
}

export function FaceBitmap({
  state,
  size,
  className,
  alt = "",
}: FaceBitmapProps) {
  const [src, setSrc] = useState(() => getBakeFrame(state));

  useEffect(() => {
    setSrc(getBakeFrame(state));
    let alive = true;
    void ensureBakeFrames().then(() => {
      if (!alive) return;
      setSrc(getBakeFrame(state));
    });
    return () => {
      alive = false;
    };
  }, [state]);

  return (
    <img
      className={faceBitmapClass(size, className)}
      data-testid="face-bitmap"
      data-face={state}
      data-size={size}
      src={src}
      alt={alt}
      draggable={false}
    />
  );
}
