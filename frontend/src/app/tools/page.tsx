"use client";

// 旧 /tools → 设置·权限与工具（plan-chat-first-ui v2）。
import { SettingsRedirect } from "@/components/settings/SettingsRedirect";

export default function ToolsRedirectPage() {
  return <SettingsRedirect section="access" />;
}
