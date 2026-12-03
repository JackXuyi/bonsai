"use client";

// 设置：索引钻取 / 分区详情（plan-chat-first-ui v2 + capability-market v2）。
import { Suspense, useEffect } from "react";
import { useRouter, useSearchParams } from "next/navigation";
import { SettingsIndex } from "@/components/settings/SettingsIndex";
import { SettingsSectionView } from "@/components/settings/SettingsSectionView";
import {
  resolveAgentLegacyHref,
  sectionById,
} from "@/lib/settingsSections";

function SettingsBody() {
  const params = useSearchParams();
  const router = useRouter();
  const raw = params.get("section");
  const tab = params.get("tab");
  const highlight = params.get("highlight");
  const openCatalog = params.get("catalog") === "1";

  const legacyHref = resolveAgentLegacyHref(raw, tab, highlight);
  useEffect(() => {
    if (legacyHref) {
      router.replace(legacyHref, { scroll: false });
    }
  }, [legacyHref, router]);

  if (legacyHref) {
    return <SettingsIndex />;
  }

  const section = sectionById(raw);
  const auditHighlight =
    highlight && /^\d+$/.test(highlight) ? Number(highlight) : null;

  if (section) {
    return (
      <SettingsSectionView
        sectionId={section.id}
        highlightId={auditHighlight}
        capabilityHighlight={highlight}
        openCatalog={openCatalog}
      />
    );
  }
  return <SettingsIndex />;
}

export default function SettingsPage() {
  return (
    <Suspense fallback={<SettingsIndex />}>
      <SettingsBody />
    </Suspense>
  );
}
