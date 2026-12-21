"use client";

// 设置右栏内容：按 section + tab 单挂（plan-settings-split v1）。
import { useEffect, useState } from "react";
import {
  SettingsPanel,
  SettingsSection,
} from "@/components/settings/SettingsShell";
import { FaceSkinCard } from "@/components/settings/FaceSkinCard";
import { PersonaNameField } from "@/components/settings/PersonaNameField";
import { ThemeCard } from "@/components/settings/ThemeCard";
import { ProactiveFrequencyCard } from "@/components/settings/ProactiveFrequencyCard";
import { PresencePreviewStage } from "@/components/settings/PresencePreviewStage";
import { CloudSection } from "@/components/settings/CloudSection";
import { LocalModelPane } from "@/components/settings/LocalModelPane";
import { LogsCard } from "@/components/settings/LogsCard";
import { LoopsCard } from "@/components/settings/LoopsCard";
import { DiagnosticsCard } from "@/components/settings/DiagnosticsCard";
import { ObservabilityCard } from "@/components/settings/ObservabilityCard";
import { SessionStatsCard } from "@/components/settings/SessionStatsCard";
import { PortabilityCard } from "@/components/settings/PortabilityCard";
import { UpdateCard } from "@/components/settings/UpdateCard";
import { JobsBusyCard } from "@/components/settings/JobsBusyCard";
import { MarketSection } from "@/components/agent/MarketSection";
import { McpSection } from "@/components/agent/McpSection";
import { SkillSection } from "@/components/agent/SkillSection";
import { McpLogsInline } from "@/components/settings/McpLogsInline";
import { AuditTimeline } from "@/components/agent/AuditTimeline";
import { AuditNavCard } from "@/components/agent/AuditNavCard";
import { PermissionAccessCatalog } from "@/components/agent/PermissionAccessCatalog";
import { PermissionTiersCard } from "@/components/agent/PermissionTiersCard";
import { MemoryOverview } from "@/components/memory/MemoryOverview";
import { MemoryActions } from "@/components/memory/MemoryActions";
import { memSecondaryLabel, memSecondaryTools } from "@/components/memory/classes";
import { ActionRow } from "@/components/tools/ActionRow";
import { PersonaCard } from "@/components/tools/PersonaCard";
import { ProfileCard } from "@/components/tools/ProfileCard";
import { RelationshipCard } from "@/components/tools/RelationshipCard";
import { AbilityCard } from "@/components/tools/AbilityCard";
import { CalendarCard } from "@/components/tools/CalendarCard";
import { MailCard } from "@/components/tools/MailCard";
import { FileCard } from "@/components/tools/FileCard";
import { WebCard } from "@/components/tools/WebCard";
import { PerceptionCard } from "@/components/tools/PerceptionCard";
import { BoundaryCard } from "@/components/tools/BoundaryCard";
import { PlanProgressCard } from "@/components/tools/PlanProgressCard";
import { ToolResult } from "@/components/tools/ToolResult";
import { ReportDialog } from "@/components/tools/ReportDialog";
import { PreviewPane } from "@/components/preview/PreviewPane";
import { PolicyControlRow } from "@/components/agent/PolicyControlRow";
import { Toggle } from "@/components/ui/Toggle";
import { useModels } from "@/hooks/useModels";
import { useLlmStore } from "@/lib/stores/llmStore";
import { useRouter } from "next/navigation";
import { mcpServerList, skillList } from "@/lib/commands";
import {
  mcpTabForHighlight,
  settingsCapabilityHref,
  skillTabForHighlight,
  type SettingsSectionId,
} from "@/lib/settingsSections";

export function SettingsSectionView({
  sectionId,
  tabId,
  highlightId = null,
  capabilityHighlight = null,
}: {
  sectionId: SettingsSectionId;
  tabId: string;
  highlightId?: number | null;
  capabilityHighlight?: string | null;
}) {
  switch (sectionId) {
    case "presence":
      return tabId === "skin" ? <PresenceSkinTab /> : <PresenceLookTab />;
    case "persona":
      return <PersonaTab tabId={tabId} />;
    case "memory":
      return <MemoryTab tabId={tabId} />;
    case "model":
      return <ModelTab tabId={tabId} />;
    case "skill":
      return (
        <SkillTab tabId={tabId} highlightId={capabilityHighlight} />
      );
    case "mcp":
      return <McpTab tabId={tabId} highlightId={capabilityHighlight} />;
    case "policy":
      return <PolicyTab tabId={tabId} />;
    case "connectors":
      return <ConnectorsTab tabId={tabId} />;
    case "sense":
      return <SenseTab tabId={tabId} />;
    case "audit":
      return <AuditTimeline variant="full" highlightId={highlightId} />;
    case "appearance":
      return <AppearanceTab />;
    case "data":
      return (
        <SettingsSection>
          <SettingsPanel>
            <PortabilityCard />
          </SettingsPanel>
        </SettingsSection>
      );
    case "runtime":
      return tabId === "loops" ? (
        <SettingsSection>
          <SettingsPanel>
            <LoopsCard />
          </SettingsPanel>
        </SettingsSection>
      ) : (
        <SettingsSection>
          <SettingsPanel>
            <JobsBusyCard />
          </SettingsPanel>
        </SettingsSection>
      );
    case "diagnostics":
      return tabId === "logs" ? (
        <SettingsSection>
          <SettingsPanel>
            <LogsCard />
            <ToolResult />
          </SettingsPanel>
        </SettingsSection>
      ) : (
        <SettingsSection>
          <SettingsPanel>
            <ObservabilityCard />
            <SessionStatsCard />
            <DiagnosticsCard />
          </SettingsPanel>
        </SettingsSection>
      );
    case "about":
      return (
        <SettingsSection>
          <SettingsPanel>
            <UpdateCard />
          </SettingsPanel>
        </SettingsSection>
      );
  }
}

function PresenceLookTab() {
  return (
    <>
      <PresencePreviewStage />
      <SettingsSection title="称呼">
        <SettingsPanel>
          <PersonaNameField embedded />
        </SettingsPanel>
      </SettingsSection>
      <SettingsSection title="主动频率">
        <SettingsPanel>
          <ProactiveFrequencyCard embedded />
        </SettingsPanel>
      </SettingsSection>
    </>
  );
}

function PresenceSkinTab() {
  return (
    <SettingsSection description="主题色在「系统 · 外观」。">
      <SettingsPanel>
        <FaceSkinCard embedded />
      </SettingsPanel>
    </SettingsSection>
  );
}

function PersonaTab({ tabId }: { tabId: string }) {
  if (tabId === "bond") {
    return (
      <SettingsSection>
        <SettingsPanel>
          <RelationshipCard />
          <AbilityCard />
        </SettingsPanel>
      </SettingsSection>
    );
  }
  if (tabId === "portrait") {
    return (
      <SettingsSection>
        <SettingsPanel>
          <ProfileCard active surface="persona" />
        </SettingsPanel>
      </SettingsSection>
    );
  }
  return (
    <SettingsSection>
      <SettingsPanel>
        <PersonaCard />
      </SettingsPanel>
    </SettingsSection>
  );
}

function MemoryTab({ tabId }: { tabId: string }) {
  const [report, setReport] = useState<{ open: boolean; md: string | null }>({
    open: false,
    md: null,
  });

  if (tabId === "maintain") {
    return (
      <>
        <SettingsSection>
          <SettingsPanel className="overflow-visible">
            <div className={memSecondaryTools}>
              <p className={memSecondaryLabel}>其它动作</p>
              <ActionRow
                onReport={(md) => {
                  setReport({ open: true, md });
                }}
              />
            </div>
            <MemoryActions onChanged={() => undefined} />
          </SettingsPanel>
        </SettingsSection>
        <ReportDialog
          open={report.open}
          md={report.md}
          onClose={() => setReport({ open: false, md: null })}
        />
      </>
    );
  }

  return (
    <SettingsSection>
      <SettingsPanel className="overflow-visible">
        <MemoryOverview showActions={false} />
      </SettingsPanel>
    </SettingsSection>
  );
}

function ModelTab({ tabId }: { tabId: string }) {
  useModels();
  const backgroundLocalOnly = useLlmStore((s) => s.backgroundLocalOnly);
  const setBackgroundLocalOnly = useLlmStore((s) => s.setBackgroundLocalOnly);
  const provider = useLlmStore((s) => s.provider);

  // 不包 SettingsPanel：外层 Card 描边会与 ModelCard / 下载行再套一层框。
  if (tabId === "cloud") {
    return (
      <div className="flex flex-col gap-2.5">
        <CloudSection />
      </div>
    );
  }

  if (tabId === "pull") {
    return (
      <div className="flex flex-col gap-2.5">
        <LocalModelPane mode="download" />
      </div>
    );
  }

  return (
    <div className="flex flex-col gap-2.5">
      <p
        className="inline-flex items-center gap-1 self-start rounded-pill bg-accent-wash px-2 py-[3px] text-[11px] font-semibold leading-[1.35] text-accent-ink"
        data-testid="model-active-chip"
      >
        对话生效：{provider === "cloud" ? "云端" : "本地"}
      </p>
      <LocalModelPane mode="installed" />
      <PolicyControlRow
        data-testid="routing-toggle"
        label="后台任务只用本地模型"
        hint="与上方对话来源独立。开启后，夜间记忆整理、总结与周报只在本机运行。"
      >
        <Toggle
          title="后台任务只用本地模型"
          checked={backgroundLocalOnly}
          onCheckedChange={(next) => void setBackgroundLocalOnly(next)}
        />
      </PolicyControlRow>
    </div>
  );
}

function SkillTab({
  tabId,
  highlightId,
}: {
  tabId: string;
  highlightId: string | null;
}) {
  const router = useRouter();

  useEffect(() => {
    if (!highlightId) return;
    let cancelled = false;
    void skillList()
      .then((list) => {
        if (cancelled) return;
        const row = list.find((s) => s.id === highlightId);
        if (!row) return;
        const next = skillTabForHighlight(row);
        if (tabId === next) return;
        router.replace(
          settingsCapabilityHref("skill", { tab: next, highlight: highlightId })
        );
      })
      .catch(() => undefined);
    return () => {
      cancelled = true;
    };
  }, [highlightId, tabId, router]);

  if (tabId === "market") {
    return (
      <SettingsSection>
        <SettingsPanel>
          <MarketSection
            kindFilter="skill"
            embedInPane
            headerMarket
            onManage={(_k, localId) => {
              router.push(
                settingsCapabilityHref("skill", { highlight: localId })
              );
            }}
          />
        </SettingsPanel>
      </SettingsSection>
    );
  }
  const pane =
    tabId === "inbox"
      ? "inbox"
      : tabId === "enabled"
        ? "enabled"
        : tabId === "installed"
          ? "installed"
          : "library";
  return (
    <SettingsSection>
      <SettingsPanel>
        <SkillSection highlightId={highlightId} embedded pane={pane} />
      </SettingsPanel>
    </SettingsSection>
  );
}

function McpTab({
  tabId,
  highlightId,
}: {
  tabId: string;
  highlightId: string | null;
}) {
  const router = useRouter();

  useEffect(() => {
    if (!highlightId) return;
    let cancelled = false;
    void mcpServerList()
      .then((list) => {
        if (cancelled) return;
        const row = list.find((s) => s.id === highlightId);
        if (!row) return;
        const next = mcpTabForHighlight(row);
        if (tabId === next) return;
        router.replace(
          settingsCapabilityHref("mcp", { tab: next, highlight: highlightId })
        );
      })
      .catch(() => undefined);
    return () => {
      cancelled = true;
    };
  }, [highlightId, tabId, router]);

  if (tabId === "market") {
    return (
      <SettingsSection>
        <SettingsPanel>
          <MarketSection
            kindFilter="mcp"
            embedInPane
            headerMarket
            onManage={(_k, localId) => {
              router.push(
                settingsCapabilityHref("mcp", { highlight: localId })
              );
            }}
          />
        </SettingsPanel>
      </SettingsSection>
    );
  }
  if (tabId === "logs") {
    return (
      <SettingsSection>
        <SettingsPanel>
          <McpLogsInline />
        </SettingsPanel>
      </SettingsSection>
    );
  }
  const pane =
    tabId === "enabled" ? "enabled" : tabId === "installed" ? "installed" : "all";
  return (
    <SettingsSection>
      <SettingsPanel>
        <McpSection highlightId={highlightId} embedded pane={pane} />
      </SettingsPanel>
    </SettingsSection>
  );
}

function PolicyTab({ tabId }: { tabId: string }) {
  if (tabId === "ask") {
    return (
      <SettingsSection description="引擎声明的只读表；不可在此改写档位。">
        <SettingsPanel>
          <PermissionAccessCatalog />
          <AuditNavCard />
        </SettingsPanel>
      </SettingsSection>
    );
  }
  return (
    <SettingsSection description="本会话预设、只读确认与云端循环上限。">
      <SettingsPanel>
        <PermissionTiersCard />
      </SettingsPanel>
    </SettingsSection>
  );
}

function ConnectorsTab({ tabId }: { tabId: string }) {
  const card =
    tabId === "mail" ? (
      <MailCard active />
    ) : tabId === "files" ? (
      <FileCard active />
    ) : tabId === "web" ? (
      <WebCard active />
    ) : (
      <CalendarCard active />
    );
  return (
    <SettingsSection>
      <SettingsPanel>{card}</SettingsPanel>
    </SettingsSection>
  );
}

function SenseTab({ tabId }: { tabId: string }) {
  if (tabId === "boundary") {
    return (
      <SettingsSection>
        <SettingsPanel>
          <BoundaryCard active />
        </SettingsPanel>
      </SettingsSection>
    );
  }
  if (tabId === "plan") {
    return (
      <SettingsSection>
        <SettingsPanel>
          <PlanProgressCard active />
        </SettingsPanel>
      </SettingsSection>
    );
  }
  return (
    <SettingsSection>
      <SettingsPanel>
        <PerceptionCard active />
      </SettingsPanel>
    </SettingsSection>
  );
}

function AppearanceTab() {
  return (
    <>
      <SettingsSection>
        <SettingsPanel>
          <ThemeCard embedded />
        </SettingsPanel>
      </SettingsSection>
      <details className="mt-3 rounded-[8px] border border-solid border-line bg-card px-3.5 py-2">
        <summary className="cursor-pointer text-[13px] font-[550] text-muted">
          表情预览
        </summary>
        <div className="pt-2">
          <PreviewPane />
        </div>
      </details>
    </>
  );
}
