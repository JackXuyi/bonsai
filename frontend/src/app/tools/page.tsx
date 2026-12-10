"use client";

// 旧 /tools → 设置·工具策略（plan-settings-split v1）。
import { SettingsRedirect } from "@/components/settings/SettingsRedirect";

export default function ToolsRedirectPage() {
  return <SettingsRedirect section="policy" />;
}
