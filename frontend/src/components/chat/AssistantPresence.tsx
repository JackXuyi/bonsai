"use client";

// W2-T1：助手回合 IM 式头像 + 显示名（plan-presence-im 消息行子集）。
import { useEffect, useState } from "react";
import { PokeFace } from "@/components/face/PokeFace";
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
  const [frame, setFrame] = useState(0);

  useEffect(() => {
    ensure();
  }, [ensure]);

  useEffect(() => {
    const id = window.setInterval(() => setFrame((f) => f + 1), 900);
    return () => window.clearInterval(id);
  }, []);

  return (
    <div className="assistant-presence" data-testid="assistant-presence">
      <div className="assistant-presence-avatar" aria-hidden={false}>
        <PokeFace size="msg" frame={frame} stateOverride={faceState} />
      </div>
      <div className="assistant-presence-body">
        <div className="assistant-presence-name">{name}</div>
        {children}
      </div>
    </div>
  );
}
