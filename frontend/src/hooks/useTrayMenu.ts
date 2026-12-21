"use client";

// 托盘菜单：同步当前会话勾选，并在启动 / 窗口再显示时消费待办。
import { useEffect } from "react";
import { useRouter } from "next/navigation";
import { traySyncCurrentSession } from "@/lib/commands";
import { subscribeSessionHydrated, useSessionStore } from "@/lib/stores/sessionStore";
import { useUiStore } from "@/lib/stores/uiStore";
import { inTauri } from "@/lib/tauriInvoke";
import { drainTrayIntent } from "@/lib/trayMenu";
import { useTauriEvent } from "@/lib/tauriListen";

export function useTrayMenu() {
  const router = useRouter();
  const windowShownAt = useUiStore((s) => s.windowShownAt);
  const currentId = useSessionStore((s) => s.currentId);

  useTauriEvent<unknown>("tray:intent", () => {
    void drainTrayIntent((href) => router.push(href));
  });

  useEffect(() => {
    if (!inTauri) return;
    void drainTrayIntent((href) => router.push(href));
  }, [router, windowShownAt]);

  useEffect(() => {
    if (!inTauri) return;
    return subscribeSessionHydrated(() => {
      const id = useSessionStore.getState().currentId;
      void traySyncCurrentSession(id).catch(() => {});
    });
  }, []);

  useEffect(() => {
    if (!inTauri || !currentId) return;
    void traySyncCurrentSession(currentId).catch(() => {});
  }, [currentId]);
}
