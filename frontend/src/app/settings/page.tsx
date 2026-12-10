"use client";

// 设置双栏：?section=&tab=（plan-settings-split v1）。
import { Suspense, useEffect, useRef } from "react";
import { useRouter, useSearchParams } from "next/navigation";
import { SettingsSectionView } from "@/components/settings/SettingsSectionView";
import { SettingsWorkspace } from "@/components/settings/SettingsWorkspace";
import {
  resolveAgentLegacyHref,
  resolveSettingsLocation,
  sectionById,
  settingsHref,
} from "@/lib/settingsSections";

function SettingsBody() {
  const params = useSearchParams();
  const router = useRouter();
  const raw = params.get("section");
  const tab = params.get("tab");
  const highlight = params.get("highlight");
  const openCatalog = params.get("catalog") === "1";

  const legacyHref = resolveAgentLegacyHref(raw, tab, highlight);
  const loc = resolveSettingsLocation({
    section: raw,
    tab,
    catalog: openCatalog,
  });

  const prevSection = useRef(loc.sectionId);
  const sectionChanged = prevSection.current !== loc.sectionId;
  useEffect(() => {
    prevSection.current = loc.sectionId;
  }, [loc.sectionId]);

  useEffect(() => {
    if (legacyHref) {
      router.replace(legacyHref, { scroll: false });
      return;
    }
    if (loc.replaced) {
      const href = settingsHref(loc.sectionId, loc.tabId);
      const keepHighlight =
        highlight && !/^\d+$/.test(highlight)
          ? `&highlight=${encodeURIComponent(highlight)}`
          : highlight && /^\d+$/.test(highlight)
            ? `&highlight=${highlight}`
            : "";
      // catalog=1 已并入 tab；规范化 URL 时丢掉 catalog
      router.replace(`${href}${keepHighlight}`, { scroll: false });
    }
  }, [legacyHref, loc.replaced, loc.sectionId, loc.tabId, highlight, router]);

  if (legacyHref) {
    return null;
  }

  const section = sectionById(loc.sectionId);
  if (!section) return null;

  const auditHighlight =
    highlight && /^\d+$/.test(highlight) ? Number(highlight) : null;
  const capabilityHighlight =
    highlight && !/^\d+$/.test(highlight) ? highlight : null;

  return (
    <SettingsWorkspace
      section={section}
      tabId={loc.tabId}
      animatePane={sectionChanged}
    >
      <SettingsSectionView
        sectionId={section.id}
        tabId={loc.tabId}
        highlightId={auditHighlight}
        capabilityHighlight={capabilityHighlight}
      />
    </SettingsWorkspace>
  );
}

export default function SettingsPage() {
  return (
    <Suspense fallback={null}>
      <SettingsBody />
    </Suspense>
  );
}
