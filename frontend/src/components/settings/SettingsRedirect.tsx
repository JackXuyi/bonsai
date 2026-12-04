"use client";

// 旧路由 → 设置分区（plan-chat-first-ui v2）。
import { useEffect } from "react";
import { useRouter } from "next/navigation";
import {
  settingsHref,
  type SettingsSectionId,
} from "@/lib/settingsSections";

export interface SettingsRedirectProps {
  section: SettingsSectionId;
}

export function SettingsRedirect({ section }: SettingsRedirectProps) {
  const router = useRouter();
  useEffect(() => {
    router.replace(settingsHref(section));
  }, [router, section]);
  return null;
}
