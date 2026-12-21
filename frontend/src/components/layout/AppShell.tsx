"use client";

// Companion 壳（plan-chat-first-ui v2）：单列内容区；无功能侧栏。
// Onboarding / Toast / 全局事件 / 快捷键在壳层挂载。
// 授权：聊天页由 Composer dock 挂 InlineApprovalBar；其它路由在此挂 toast 条。
import { OnboardingFlow } from "@/components/onboarding/OnboardingFlow";
import { CloudOptinHost } from "@/components/CloudOptinHost";
import { ToastHost } from "@/components/ToastHost";
import { InlineApprovalBar } from "@/components/agent/InlineApprovalBar";
import { McpElicitationDialog } from "@/components/agent/McpElicitationDialog";
import { McpRootsConfirmDialog } from "@/components/agent/McpRootsConfirmDialog";
import { usePathname } from "next/navigation";
import { useEffect } from "react";
import { useAppEvents } from "@/hooks/useAppEvents";
import { useAppShortcuts } from "@/hooks/useAppShortcuts";
import { useTrayFaceIcon } from "@/hooks/useTrayFaceIcon";
import { useTrayMenu } from "@/hooks/useTrayMenu";
import { useLlmStore } from "@/lib/stores/llmStore";
import { applyTheme, readStoredThemeId } from "@/lib/theme";
import { usePersonaStore } from "@/lib/stores/personaStore";
import { useUpdatePrefsStore } from "@/lib/stores/useUpdatePrefsStore";
import { silentCheckAvailable } from "@/lib/appUpdate";
import { toast } from "@/lib/stores/uiStore";
import { appContent, appContentChat, appPage, appShell } from "./chromeClasses";

export function AppShell({ children }: { children: React.ReactNode }) {
  useAppEvents();
  useAppShortcuts();
  useTrayFaceIcon();
  useTrayMenu();
  const pathname = usePathname();
  const onChat = pathname === "/";

  useEffect(() => {
    void useLlmStore.getState().load();
    applyTheme(readStoredThemeId());
    usePersonaStore.getState().ensureLoaded();
  }, []);

  // plan-app-updater：opt-in 启动检查；仅通知，不自动安装。
  useEffect(() => {
    if (!useUpdatePrefsStore.getState().autoCheckOnLaunch) return;
    let cancelled = false;
    void (async () => {
      const next = await silentCheckAvailable();
      if (cancelled || !next) return;
      toast(`发现新版本 ${next.version} — 可在设置 → 关于中更新`);
    })();
    return () => {
      cancelled = true;
    };
  }, []);

  return (
    <main className={appShell}>
      <div className={onChat ? appContentChat : appContent}>
        <div className={appPage}>{children}</div>
      </div>
      <OnboardingFlow />
      <CloudOptinHost />
      <ToastHost />
      <McpElicitationDialog />
      <McpRootsConfirmDialog />
      {!onChat ? <InlineApprovalBar placement="toast" /> : null}
    </main>
  );
}
