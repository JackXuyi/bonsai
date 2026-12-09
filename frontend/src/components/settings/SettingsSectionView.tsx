"use client";

// 设置分区详情：按 section 组装既有卡片（plan-chat-first-ui v2 + settings shell）。
import { useState } from "react";
import { tabBody } from "@/components/layout/chromeClasses";
import { SecondaryChrome } from "@/components/layout/SecondaryChrome";
import { FaceSkinCard } from "@/components/settings/FaceSkinCard";
import { PersonaNameField } from "@/components/settings/PersonaNameField";
import { ThemeCard } from "@/components/settings/ThemeCard";
import { ModelSection } from "@/components/settings/ModelSection";
import {
  SettingsPanel,
  SettingsSection,
} from "@/components/settings/SettingsShell";
import { CapabilitySection } from "@/components/settings/CapabilitySection";
import { LogsCard } from "@/components/settings/LogsCard";
import { LoopsCard } from "@/components/settings/LoopsCard";
import { DiagnosticsCard } from "@/components/settings/DiagnosticsCard";
import { ObservabilityCard } from "@/components/settings/ObservabilityCard";
import { SessionStatsCard } from "@/components/settings/SessionStatsCard";
import { PortabilityCard } from "@/components/settings/PortabilityCard";
import { UpdateCard } from "@/components/settings/UpdateCard";
import { ProactiveFrequencyCard } from "@/components/settings/ProactiveFrequencyCard";
import { JobsBusyCard } from "@/components/settings/JobsBusyCard";
import { PersonaPresenceStage } from "@/components/settings/PersonaPresenceStage";
import { PresencePreviewStage } from "@/components/settings/PresencePreviewStage";
import { memSecondaryLabel, memSecondaryTools } from "@/components/memory/classes";
import { MemoryOverview } from "@/components/memory/MemoryOverview";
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
import { AuditNavCard } from "@/components/agent/AuditNavCard";
import { AuditTimeline } from "@/components/agent/AuditTimeline";
import { PermissionAccessCatalog } from "@/components/agent/PermissionAccessCatalog";
import { PermissionTiersCard } from "@/components/agent/PermissionTiersCard";
import { ToolResult } from "@/components/tools/ToolResult";
import { ReportDialog } from "@/components/tools/ReportDialog";
import { PreviewPane } from "@/components/preview/PreviewPane";
import {
  sectionById,
  settingsHref,
  type SettingsSectionId,
} from "@/lib/settingsSections";

export function SettingsSectionView({
  sectionId,
  highlightId = null,
  capabilityHighlight = null,
  openCatalog = false,
}: {
  sectionId: string;
  /** 审计时间线数字 id */
  highlightId?: number | null;
  /** MCP / Skill 本机条目 id */
  capabilityHighlight?: string | null;
  openCatalog?: boolean;
}) {
  const def = sectionById(sectionId);
  const title = def?.label ?? "设置";
  const id = (def?.id ?? "ops") as SettingsSectionId;

  return (
    <>
      <SecondaryChrome
        title={title}
        description={def?.blurb}
        backHref={settingsHref()}
        backLabel="返回设置"
      />
      <div className={`${tabBody} settings-section-body mx-auto w-full max-w-settings gap-s4 pb-6`}>
        <SectionBody
          id={id}
          highlightId={highlightId}
          capabilityHighlight={capabilityHighlight}
          openCatalog={openCatalog}
        />
      </div>
    </>
  );
}

function SectionBody({
  id,
  highlightId,
  capabilityHighlight,
  openCatalog,
}: {
  id: SettingsSectionId;
  highlightId: number | null;
  capabilityHighlight: string | null;
  openCatalog: boolean;
}) {
  switch (id) {
    case "presence":
      return <PresenceSection />;
    case "persona":
      return (
        <>
          <PersonaPresenceStage />
          <SettingsSection title="人格与关系">
            <SettingsPanel
              className="persona-story-panel flex flex-col"
              data-testid="persona-story-panel"
            >
              <PersonaCard />
              <RelationshipCard />
              <AbilityCard />
              <ProfileCard active surface="persona" />
            </SettingsPanel>
          </SettingsSection>
        </>
      );
    case "memory":
      return <MemorySection />;
    case "model":
      return (
        <SettingsSection title="模型来源">
          <SettingsPanel>
            <ModelSection embedded />
          </SettingsPanel>
        </SettingsSection>
      );
    case "mcp":
      return (
        <CapabilitySection
          kind="mcp"
          highlightId={capabilityHighlight}
          openCatalog={openCatalog}
        />
      );
    case "skill":
      return (
        <CapabilitySection
          kind="skill"
          highlightId={capabilityHighlight}
          openCatalog={openCatalog}
        />
      );
    case "access":
      return <AccessSection />;
    case "audit":
      return <AuditTimeline variant="full" highlightId={highlightId} />;
    case "ops":
      return <OpsSection />;
  }
}

function PresenceSection() {
  return (
    <>
      <PresencePreviewStage />

      <SettingsSection title="称呼">
        <SettingsPanel>
          <PersonaNameField embedded />
        </SettingsPanel>
      </SettingsSection>

      <SettingsSection title="外观">
        <SettingsPanel>
          <FaceSkinCard embedded />
          <ThemeCard embedded />
        </SettingsPanel>
      </SettingsSection>

      <SettingsSection title="主动频率">
        <SettingsPanel>
          <ProactiveFrequencyCard embedded />
        </SettingsPanel>
      </SettingsSection>

      <SettingsSection title="表情预览">
        <SettingsPanel>
          <PreviewPane />
        </SettingsPanel>
      </SettingsSection>
    </>
  );
}

function AccessSection() {
  return (
    <>
      <SettingsSection
        title="工具策略"
        description="本会话预设、只读确认与云端循环上限。"
      >
        <SettingsPanel>
          <PermissionTiersCard />
        </SettingsPanel>
      </SettingsSection>

      <SettingsSection
        title="档位一览"
        description="引擎声明的只读表；不可在此改写档位。"
      >
        <SettingsPanel>
          <PermissionAccessCatalog />
          <AuditNavCard />
        </SettingsPanel>
      </SettingsSection>

      <SettingsSection
        title="连接器"
        description="系统能力接入；默认最小权限，开启后才授权与配置。"
      >
        <SettingsPanel>
          <CalendarCard active />
          <MailCard active />
          <FileCard active />
          <WebCard active />
        </SettingsPanel>
      </SettingsSection>

      <SettingsSection title="边界与感知">
        <SettingsPanel>
          <PerceptionCard active />
          <BoundaryCard active />
          <PlanProgressCard active />
        </SettingsPanel>
      </SettingsSection>
    </>
  );
}

function OpsSection() {
  return (
    <>
      <SettingsSection title="关于与更新">
        <SettingsPanel>
          <UpdateCard />
        </SettingsPanel>
      </SettingsSection>

      <SettingsSection title="数据">
        <SettingsPanel>
          <PortabilityCard />
        </SettingsPanel>
      </SettingsSection>

      <SettingsSection title="作业与循环">
        <SettingsPanel>
          <JobsBusyCard />
          <LoopsCard />
        </SettingsPanel>
      </SettingsSection>

      <SettingsSection title="观测与诊断">
        <SettingsPanel>
          <ObservabilityCard />
          <SessionStatsCard />
          <DiagnosticsCard />
          <LogsCard />
          <AuditNavCard />
          <ToolResult />
        </SettingsPanel>
      </SettingsSection>
    </>
  );
}

function MemorySection() {
  const [report, setReport] = useState<{ open: boolean; md: string | null }>({
    open: false,
    md: null,
  });
  return (
    <>
      <SettingsSection title="记忆">
        {/* overflow-visible 盖过面板默认 overflow-hidden，sticky 才能相对 .tab-body 吸附 */}
        <SettingsPanel className="overflow-visible">
          <MemoryOverview
            secondary={
              <div className={memSecondaryTools}>
                <p className={memSecondaryLabel}>其它动作</p>
                <ActionRow
                  onReport={(md) => {
                    setReport({ open: true, md });
                  }}
                />
              </div>
            }
          />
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
