"use client";

// 旧 /face → 设置·形象（plan-chat-first-ui v2）。
import { SettingsRedirect } from "@/components/settings/SettingsRedirect";

export default function FaceRedirectPage() {
  return <SettingsRedirect section="presence" />;
}
