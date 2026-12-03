"use client";

// 设置 · MCP / Skill：页顶嵌本 kind 目录 + 本机管理（plan-capability-market v2）。
import { useCallback, useEffect, useRef } from "react";
import { useRouter } from "next/navigation";
import { MarketSection } from "@/components/agent/MarketSection";
import { McpSection } from "@/components/agent/McpSection";
import { SkillSection } from "@/components/agent/SkillSection";
import {
  SettingsPanel,
  SettingsSection,
} from "@/components/settings/SettingsShell";
import {
  settingsCapabilityHref,
  type CapabilityKind,
} from "@/lib/settingsSections";

export function CapabilitySection({
  kind,
  highlightId = null,
  openCatalog = false,
}: {
  kind: CapabilityKind;
  highlightId?: string | null;
  openCatalog?: boolean;
}) {
  const router = useRouter();
  const catalogRef = useRef<HTMLDivElement>(null);

  useEffect(() => {
    if (!openCatalog) return;
    const t = window.setTimeout(() => {
      catalogRef.current?.scrollIntoView({ block: "start", behavior: "smooth" });
    }, 80);
    return () => window.clearTimeout(t);
  }, [openCatalog, kind]);

  useEffect(() => {
    if (!highlightId) return;
    const t = window.setTimeout(() => {
      const el = document.querySelector(
        `[data-capability-id="${CSS.escape(highlightId)}"]`
      );
      el?.scrollIntoView({ block: "nearest", behavior: "smooth" });
    }, 120);
    return () => window.clearTimeout(t);
  }, [highlightId, kind]);

  const onManage = useCallback(
    (target: CapabilityKind, localId?: string) => {
      if (target === kind) {
        if (!localId) return;
        const el = document.querySelector(
          `[data-capability-id="${CSS.escape(localId)}"]`
        );
        el?.scrollIntoView({ block: "nearest", behavior: "smooth" });
        return;
      }
      router.push(
        settingsCapabilityHref(target, {
          highlight: localId,
        })
      );
    },
    [kind, router]
  );

  return (
    <>
      <div ref={catalogRef} data-testid={`capability-catalog-${kind}`}>
        <SettingsSection title="从目录安装">
          <SettingsPanel>
            <MarketSection kindFilter={kind} onManage={onManage} />
          </SettingsPanel>
        </SettingsSection>
      </div>

      <SettingsSection title={kind === "mcp" ? "本机 MCP" : "本机 Skill"}>
        <SettingsPanel>
          {kind === "mcp" ? (
            <McpSection highlightId={highlightId} embedded />
          ) : (
            <SkillSection highlightId={highlightId} embedded />
          )}
        </SettingsPanel>
      </SettingsSection>
    </>
  );
}
