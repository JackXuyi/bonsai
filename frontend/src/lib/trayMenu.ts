// 托盘菜单意图：开窗后由前端消费（切会话 / 进设置 / 关于）。
import { trayTakeIntent } from "@/lib/commands";
import { settingsHref } from "@/lib/settingsSections";
import { useChatStore } from "@/lib/stores/chatStore";
import { useSessionStore } from "@/lib/stores/sessionStore";
import { toast } from "@/lib/stores/uiStore";
import { inTauri } from "@/lib/tauriInvoke";
import type { TrayIntent } from "@/lib/types";

export const TRAY_BUSY_SWITCH = "等这一轮说完再切换";

export async function drainTrayIntent(
  navigate: (href: string) => void,
): Promise<TrayIntent | null> {
  if (!inTauri) return null;
  let intent: TrayIntent | null = null;
  try {
    intent = await trayTakeIntent();
  } catch {
    return null;
  }
  if (!intent) return null;
  await applyTrayIntent(intent, navigate);
  return intent;
}

export async function applyTrayIntent(
  intent: TrayIntent,
  navigate: (href: string) => void,
): Promise<void> {
  if (intent.kind === "session") {
    if (useChatStore.getState().chatting) {
      toast(TRAY_BUSY_SWITCH);
      return;
    }
    await useSessionStore.getState().load();
    const exists = useSessionStore
      .getState()
      .list.some((row) => row.id === intent.id && !row.archived);
    if (!exists) return;
    useSessionStore.getState().switchTo(intent.id);
    navigate("/");
    return;
  }
  if (intent.kind === "about") {
    navigate(settingsHref("about"));
    return;
  }
  navigate("/settings");
}
