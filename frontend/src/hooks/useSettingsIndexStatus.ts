"use client";

// 设置索引行状态摘要（有真实数据才显示）。
import { useEffect, useMemo, useState } from "react";
import { faceSkinById } from "@/components/face/skins";
import { useModels } from "@/hooks/useModels";
import {
  ensureFaceSkinsLoaded,
  useFaceSkinStore,
} from "@/lib/stores/faceSkinStore";
import { useLlmStore } from "@/lib/stores/llmStore";
import { modelIndexStatus } from "@/lib/modelLabel";
import { THEMES, readStoredThemeId } from "@/lib/theme";
import type { SettingsSectionId } from "@/lib/settingsSections";

export function useSettingsIndexStatus(): Partial<
  Record<SettingsSectionId, string>
> {
  useModels();
  const skinId = useFaceSkinStore((s) => s.skinId);
  const customSkins = useFaceSkinStore((s) => s.customSkins);
  const loaded = useLlmStore((s) => s.loaded);
  const provider = useLlmStore((s) => s.provider);
  const localModel = useLlmStore((s) => s.localModel);
  const activeId = useLlmStore((s) => s.activeId);
  const cloudEntries = useLlmStore((s) => s.cloudEntries);
  const [themeLabel, setThemeLabel] = useState(
    () => THEMES.find((t) => t.id === readStoredThemeId())?.label ?? ""
  );

  useEffect(() => {
    ensureFaceSkinsLoaded();
  }, []);

  useEffect(() => {
    const sync = () => {
      setThemeLabel(
        THEMES.find((t) => t.id === readStoredThemeId())?.label ?? ""
      );
    };
    sync();
    window.addEventListener("storage", sync);
    return () => window.removeEventListener("storage", sync);
  }, []);

  return useMemo(() => {
    const skin = faceSkinById(skinId, customSkins);
    const presenceParts = [skin?.name, themeLabel].filter(Boolean);
    const out: Partial<Record<SettingsSectionId, string>> = {};
    if (presenceParts.length > 0) {
      out.presence = presenceParts.join(" · ");
    }
    out.model = modelIndexStatus(
      loaded,
      provider,
      localModel,
      activeId,
      cloudEntries
    );
    return out;
  }, [
    skinId,
    customSkins,
    themeLabel,
    loaded,
    provider,
    localModel,
    activeId,
    cloudEntries,
  ]);
}
