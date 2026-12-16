/** Personal Agent S1：本地诚实条 → 云端 + 做。 */

import { sessionSetRunMode } from "@/lib/commands";
import { settingsHref } from "@/lib/settingsSections";
import { useLlmStore } from "@/lib/stores/llmStore";
import { useSessionStore } from "@/lib/stores/sessionStore";
import { toast } from "@/lib/stores/uiStore";
import { inTauri } from "@/lib/tauriInvoke";

export type SwitchCloudDoResult =
  | { ok: true }
  | { ok: false; reason: "no_cloud" | "no_session" | "error" };

/**
 * 有云端条目则激活第一条（或已激活的云端）并设 run_mode=do；
 * 无云端配置则返回 no_cloud（调用方跳转设置）。
 */
export async function switchCloudAndDo(
  sessionId: string | null | undefined
): Promise<SwitchCloudDoResult> {
  if (!sessionId) return { ok: false, reason: "no_session" };
  const llm = useLlmStore.getState();
  const entries = llm.cloudEntries ?? [];
  if (entries.length === 0) {
    return { ok: false, reason: "no_cloud" };
  }
  try {
    const activeCloud =
      llm.provider === "cloud" && llm.activeId?.startsWith("cloud:")
        ? llm.activeId.replace(/^cloud:/, "")
        : null;
    const entryId = activeCloud && entries.some((e) => e.id === activeCloud)
      ? activeCloud
      : entries[0].id;
    if (inTauri) {
      await llm.activateCloud(entryId);
      await sessionSetRunMode(sessionId, "do");
      await useSessionStore.getState().load();
    } else {
      await llm.activateId(`cloud:${entryId}`);
    }
    toast("已切到云端并设为「做」");
    return { ok: true };
  } catch {
    toast("切换云端失败");
    return { ok: false, reason: "error" };
  }
}

export function cloudSettingsHref(): string {
  return settingsHref("model", "cloud");
}
