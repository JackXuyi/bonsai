"use client";

// 人格页第一屏舞台（spec-l0/l1）：3D 优先；首次 hint 一次。
import { useEffect, useState } from "react";
import { Model3DStage } from "@/components/face/model3d/Model3DStage";
import { SettingsPanel } from "@/components/settings/SettingsShell";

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
    <SettingsPanel
      stage
      className="persona-presence-stage"
      data-testid="persona-presence-stage"
    >
      <Model3DStage size="lg" />
      <p className="hint-line" data-testid="persona-stage-hint">
        {showHint
          ? "拖一拖 · 点头点身 · 双击回正"
          : "拖一拖转个身；点一下跟它打招呼。"}
      </p>
    </SettingsPanel>
  );
}

/** 测试用 */
export const PERSONA_3D_HINT_KEY = HINT_KEY;
