"use client";

// 人格页第一屏舞台（spec-l0/l1 · v3 P1）：stage-bleed 去相框；hint 叠舞台下沿。
import { useEffect, useState } from "react";
import { stageBleed, stageBleedHint } from "@/components/face/faceClasses";
import { Model3DStage } from "@/components/face/model3d/Model3DStage";

const HINT_KEY = "bonsai-persona-3d-hint-v1";

export function PersonaPresenceStage() {
  const [showHint, setShowHint] = useState(false);

  useEffect(() => {
    try {
      if (localStorage.getItem(HINT_KEY)) return;
      setShowHint(true);
      localStorage.setItem(HINT_KEY, "1");
    } catch {
      setShowHint(true);
    }
  }, []);

  return (
    <div
      className={`${stageBleed} persona-presence-stage`}
      data-testid="persona-presence-stage"
    >
      <Model3DStage size="lg" />
      <p className={stageBleedHint} data-testid="persona-stage-hint">
        {showHint
          ? "点一点跟它打招呼"
          : "点一下跟它打招呼。"}
      </p>
    </div>
  );
}

/** 测试用 */
export const PERSONA_3D_HINT_KEY = HINT_KEY;
