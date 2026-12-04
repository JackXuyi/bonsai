"use client";

// W2-T1 + persona-3d L6：助手回合头像吃烘焙帧（无 per-message WebGL）。
import { useEffect } from "react";
import { FaceBitmap } from "@/components/face/model3d/FaceBitmap";
import { usePersonaStore } from "@/lib/stores/personaStore";
import type { FaceState } from "@/lib/types";

export function AssistantPresence({
  faceState,
  children,
}: {
  faceState: FaceState;
  children: React.ReactNode;
}) {
  const name = usePersonaStore((s) => s.name);
  const ensure = usePersonaStore((s) => s.ensureLoaded);

  useEffect(() => {
    ensure();
  }, [ensure]);

  return (
    <div className="assistant-presence" data-testid="assistant-presence">
      <div className="assistant-presence-avatar" aria-hidden={false}>
        <FaceBitmap state={faceState} size="msg" alt="" />
      </div>
      <div className="assistant-presence-body">
        <div className="assistant-presence-name">{name}</div>
        {children}
      </div>
    </div>
  );
}
