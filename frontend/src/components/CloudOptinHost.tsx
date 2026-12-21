"use client";

// 壳层云端 opt-in：任意路由切云端都走同一张警示。
import { CloudOptinModal } from "@/components/CloudOptinModal";
import { switchCloudAndDo } from "@/lib/switchCloudDo";
import { useLlmStore } from "@/lib/stores/llmStore";
import { useUiStore } from "@/lib/stores/uiStore";

export function CloudOptinHost() {
  const intent = useUiStore((s) => s.cloudOptinIntent);
  if (!intent) return null;

  return (
    <CloudOptinModal
      onCancel={() => useUiStore.getState().clearCloudOptin()}
      onConfirm={() => {
        const pending = useUiStore.getState().cloudOptinIntent;
        useUiStore.getState().ackCloudOptin();
        useUiStore.getState().clearCloudOptin();
        if (!pending) return;
        if (pending.type === "activate") {
          void useLlmStore.getState().activateCloud(pending.entryId);
          return;
        }
        void switchCloudAndDo(pending.sessionId);
      }}
    />
  );
}
