"use client";

// W2-T1 + persona-3d L6：助手回合头像吃烘焙帧（无 per-message WebGL）。
import { useEffect } from "react";
import { cn } from "@/lib/cn";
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
    <div
      className={cn(
        "flex w-full max-w-[min(88%,640px)] items-start gap-2.5 self-start",
        "[&_.bubble.bot]:max-w-full [&_.msg-actions]:self-start [&_.turn-failure]:max-w-full"
      )}
      data-testid="assistant-presence"
    >
      <div className="mt-0.5 flex-none" aria-hidden={false}>
        <FaceBitmap state={faceState} size="msg" alt="" />
      </div>
      <div className="flex min-w-0 flex-auto flex-col items-start gap-0.5">
        <div className="pl-0.5 text-[11.5px] leading-[1.3] text-muted">{name}</div>
        {children}
      </div>
    </div>
  );
}
