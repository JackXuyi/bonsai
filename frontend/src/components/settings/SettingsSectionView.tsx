"use client";

// 设置右栏内容：按 section + tab 单挂（plan-settings-split v1）。
import { useState } from "react";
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
import { Toggle } from "@/components/ui/Toggle";
import { useModels } from "@/hooks/useModels";
import { useLlmStore } from "@/lib/stores/llmStore";
import { useRouter } from "next/navigation";
import { cn } from "@/lib/cn";
import { hintLine } from "@/lib/uiText";
import { routingHint, routingRow } from "@/components/settings/settingsClasses";
import {
  settingsCapabilityHref,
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
        <SettingsSection title="可携带">
          <SettingsPanel>
            <PortabilityCard />
          </SettingsPanel>
        </SettingsSection>
      );
    case "runtime":
      return tabId === "loops" ? (
        <SettingsSection title="循环">
          <SettingsPanel>
            <LoopsCard />
          </SettingsPanel>
        </SettingsSection>
      ) : (
        <SettingsSection title="作业">
          <SettingsPanel>
            <JobsBusyCard />
          </SettingsPanel>
        </SettingsSection>
      );
    case "diagnostics":
      return tabId === "logs" ? (
        <SettingsSection title="日志">
          <SettingsPanel>
            <LogsCard />
            <ToolResult />
          </SettingsPanel>
        </SettingsSection>
      ) : (
        <SettingsSection title="状态">
          <SettingsPanel>
            <ObservabilityCard />
            <SessionStatsCard />
            <DiagnosticsCard />
          </SettingsPanel>
        </SettingsSection>
      );
    case "about":
      return (
        <SettingsSection title="更新">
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
    <SettingsSection
      title="皮肤"
      description="主题色在「系统 · 外观」。"
    >
      <SettingsPanel>
        <FaceSkinCard embedded />
      </SettingsPanel>
    </SettingsSection>
  );
}

function PersonaTab({ tabId }: { tabId: string }) {
  if (tabId === "bond") {
    return (
      <SettingsSection title="关系与能力">
        <SettingsPanel>
          <RelationshipCard />
          <AbilityCard />
        </SettingsPanel>
      </SettingsSection>
    );
  }
  if (tabId === "portrait") {
    return (
      <SettingsSection title="画像">
        <SettingsPanel>
          <ProfileCard active surface="persona" />
        </SettingsPanel>
      </SettingsSection>
    );
  }
  return (
    <SettingsSection title="人格">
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
        <SettingsSection title="整理">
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
    <SettingsSection title="浏览">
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

  if (tabId === "cloud") {
    return (
      <SettingsSection title="云端">
        <SettingsPanel>
          <div className="settings-embed">
            <CloudSection />
          </div>
        </SettingsPanel>
      </SettingsSection>
    );
  }

  if (tabId === "pull") {
    return (
      <SettingsSection title="下载">
        <SettingsPanel>
          <div className="settings-embed">
            <LocalModelPane mode="download" />
          </div>
        </SettingsPanel>
      </SettingsSection>
    );
  }

  return (
    <SettingsSection title="本地">
      <SettingsPanel>
        <div className="settings-embed flex flex-col gap-2.5">
          <p
            className="inline-flex items-center gap-1 px-2 py-[3px] text-[11px] font-semibold leading-[1.35] text-accent-ink rounded-pill bg-accent-wash self-start"
            data-testid="model-active-chip"
          >
            对话生效：{provider === "cloud" ? "云端" : "本地"}
          </p>
          <LocalModelPane mode="installed" />
          <div className={routingRow} data-testid="routing-toggle">
            <Toggle
              title="后台任务只用本地模型"
              label="后台任务只用本地模型"
              checked={backgroundLocalOnly}
              onCheckedChange={(next) => void setBackgroundLocalOnly(next)}
            />
            <p className={cn(hintLine, routingHint)}>
              与上方对话来源独立。开启后，夜间记忆整理、总结与周报只在本机运行。
            </p>
          </div>
        </div>
      </SettingsPanel>
    </SettingsSection>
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
  if (tabId === "catalog") {
    return (
      <SettingsSection title="目录">
        <SettingsPanel>
          <MarketSection
            kindFilter="skill"
            embedInPane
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
  return (
    <SettingsSection title={tabId === "inbox" ? "待处理" : "已入库"}>
      <SettingsPanel>
        <SkillSection
          highlightId={highlightId}
          embedded
          pane={tabId === "inbox" ? "inbox" : "installed"}
        />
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
  if (tabId === "catalog") {
    return (
      <SettingsSection title="目录">
        <SettingsPanel>
          <MarketSection
            kindFilter="mcp"
            embedInPane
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
      <SettingsSection title="日志">
        <SettingsPanel>
          <McpLogsInline />
        </SettingsPanel>
      </SettingsSection>
    );
  }
  return (
    <SettingsSection title="本机">
      <SettingsPanel>
        <McpSection highlightId={highlightId} embedded />
      </SettingsPanel>
    </SettingsSection>
  );
}

function PolicyTab({ tabId }: { tabId: string }) {
  if (tabId === "ask") {
    return (
      <SettingsSection
        title="Ask 与预算"
        description="引擎声明的只读表；不可在此改写档位。"
      >
        <SettingsPanel>
          <PermissionAccessCatalog />
          <AuditNavCard />
        </SettingsPanel>
      </SettingsSection>
    );
  }
  return (
    <SettingsSection
      title="档位"
      description="本会话预设、只读确认与云端循环上限。"
    >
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
    <SettingsSection title="连接器">
      <SettingsPanel>{card}</SettingsPanel>
    </SettingsSection>
  );
}

function SenseTab({ tabId }: { tabId: string }) {
  if (tabId === "boundary") {
    return (
      <SettingsSection title="边界">
        <SettingsPanel>
          <BoundaryCard active />
        </SettingsPanel>
      </SettingsSection>
    );
  }
  if (tabId === "plan") {
    return (
      <SettingsSection title="计划">
        <SettingsPanel>
          <PlanProgressCard active />
        </SettingsPanel>
      </SettingsSection>
    );
  }
  return (
    <SettingsSection title="感知">
      <SettingsPanel>
        <PerceptionCard active />
      </SettingsPanel>
    </SettingsSection>
  );
}

function AppearanceTab() {
  return (
    <>
      <SettingsSection title="主题">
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
