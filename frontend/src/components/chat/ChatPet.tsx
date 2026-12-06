"use client";

// 输入框右上角互动头像（plan-presence-im + persona-3d L5）：
// 活 3D pet 子集；流式 thinking；失败回落 PokeFace。
import { useEffect } from "react";
import { Model3DStage } from "@/components/face/model3d/Model3DStage";
import { usePersonaStore } from "@/lib/stores/personaStore";
import type { FaceState } from "@/lib/types";
import { chatPet } from "./composerClasses";

export function ChatPet({ chatting }: { chatting: boolean }) {
  const ensurePersona = usePersonaStore((s) => s.ensureLoaded);

  useEffect(() => {
    ensurePersona();
  }, [ensurePersona]);

  const override: FaceState | undefined = chatting ? "thinking" : undefined;

  return (
    <div className={chatPet} data-testid="chat-pet" aria-hidden={false}>
      <Model3DStage size="md" mode="pet" stateOverride={override} />
    </div>
  );
}
