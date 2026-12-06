"use client";

// 存在感：短名 + 情绪点 + 迷你烘焙脸（L6，与消息同源缓存）。
import { FaceBitmap } from "@/components/face/model3d/FaceBitmap";
import { MOODS, MOOD_COLORS } from "@/components/face/frames";
import { useUiStore } from "@/lib/stores/uiStore";
import {
  moodDot,
  presenceBadge,
  presenceMeta,
  presenceMood,
  presenceName,
} from "./chromeClasses";

export function PresenceBadge() {
  const faceState = useUiStore((s) => s.faceState);

  return (
    <div className={presenceBadge} data-testid="presence-badge">
      <div className={presenceMeta}>
        <span className={presenceName}>阿盆</span>
        <span className={presenceMood}>
          <span
            className={moodDot}
            style={{ background: MOOD_COLORS[faceState] ?? MOOD_COLORS.calm }}
            aria-hidden="true"
          />
          {MOODS[faceState] ?? MOODS.calm}
        </span>
      </div>
      <FaceBitmap state={faceState} size="xs" alt="" />
    </div>
  );
}
