/** 云端首次切换闸：设置页 / ModelChip / 办事 CTA 共用。 */

import { useLlmStore } from "@/lib/stores/llmStore";
import { useUiStore, type CloudOptinIntent } from "@/lib/stores/uiStore";

/** 已确认则立刻切；否则挂起意图，由壳层弹窗承接。 */
export function requestCloudActivate(entryId: string): void {
  if (!useUiStore.getState().cloudOptinAcked) {
    useUiStore.getState().openCloudOptin({ type: "activate", entryId });
    return;
  }
  void useLlmStore.getState().activateCloud(entryId);
}

export function requestCloudOptin(intent: CloudOptinIntent): void {
  useUiStore.getState().openCloudOptin(intent);
}
