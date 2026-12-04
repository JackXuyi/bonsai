"use client";

// 存在感：短名 + 情绪点 + 迷你烘焙脸（L6，与消息同源缓存）。
import { FaceBitmap } from "@/components/face/model3d/FaceBitmap";
import { MOODS, MOOD_COLORS } from "@/components/face/frames";
import { useUiStore } from "@/lib/stores/uiStore";

export function PresenceBadge() {
  const faceState = useUiStore((s) => s.faceState);

  return (
    <div className="presence-badge" data-testid="presence-badge">
      <div className="presence-meta">
        <span className="presence-name">阿盆</span>
        <span className="presence-mood">
          <span
            className="mood-dot"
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
