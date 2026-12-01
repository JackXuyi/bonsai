"use client";

// 设置分区详情：按 section 组装既有卡片（plan-chat-first-ui v2）。
import { useState } from "react";
import { SecondaryChrome } from "@/components/layout/SecondaryChrome";
import { FaceSkinCard } from "@/components/settings/FaceSkinCard";
import { PersonaNameField } from "@/components/settings/PersonaNameField";
import { ThemeCard } from "@/components/settings/ThemeCard";
import { ModelSection } from "@/components/settings/ModelSection";
import { McpSection } from "@/components/agent/McpSection";
import { SkillSection } from "@/components/agent/SkillSection";
import { LogsCard } from "@/components/settings/LogsCard";
import { LoopsCard } from "@/components/settings/LoopsCard";
import { DiagnosticsCard } from "@/components/settings/DiagnosticsCard";
import { ObservabilityCard } from "@/components/settings/ObservabilityCard";
import { SessionStatsCard } from "@/components/settings/SessionStatsCard";
import { PortabilityCard } from "@/components/settings/PortabilityCard";
import { ProactiveFrequencyCard } from "@/components/settings/ProactiveFrequencyCard";
import { JobsBusyCard } from "@/components/settings/JobsBusyCard";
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
import { PermissionTiersCard } from "@/components/agent/PermissionTiersCard";
import { ToolResult } from "@/components/tools/ToolResult";
import { ReportDialog } from "@/components/tools/ReportDialog";
import { PreviewPane } from "@/components/preview/PreviewPane";
import { PokeFace } from "@/components/face/PokeFace";
import { useFaceFrame } from "@/hooks/useFaceFrame";
import {
  sectionById,
  settingsHref,
  type SettingsSectionId,
} from "@/lib/settingsSections";

export function SettingsSectionView({
  sectionId,
  highlightId = null,
}: {
  sectionId: string;
  highlightId?: number | null;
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
      <div className="tab-body settings-section-body">
        <SectionBody id={id} highlightId={highlightId} />
      </div>
    </>
  );
}

function SectionBody({
  id,
  highlightId,
}: {
  id: SettingsSectionId;
  highlightId: number | null;
}) {
  switch (id) {
    case "presence":
      return (
        <>
          <PresenceSection />
          <ProactiveFrequencyCard />
        </>
      );
    case "persona":
      return (
        <>
          <PersonaCard />
          <ProfileCard active />
          <RelationshipCard />
          <AbilityCard />
        </>
      );
    case "memory":
      return <MemorySection />;
    case "model":
      return <ModelSection />;
    case "agent":
      return (
        <>
          <McpSection />
          <SkillSection />
        </>
      );
    case "access":
      return (
        <>
          <PermissionTiersCard />
          <AuditNavCard />
          <CalendarCard active />
          <MailCard active />
          <FileCard active />
          <WebCard active />
          <PerceptionCard active />
          <BoundaryCard active />
          <PlanProgressCard active />
        </>
      );
    case "audit":
      return <AuditTimeline variant="full" highlightId={highlightId} />;
    case "ops":
      return (
        <>
          <PortabilityCard />
          <JobsBusyCard />
          <LoopsCard />
          <ObservabilityCard />
          <SessionStatsCard />
          <DiagnosticsCard />
          <LogsCard />
          <AuditNavCard />
          <ToolResult />
        </>
      );
  }
}

function PresenceSection() {
  const frame = useFaceFrame();
  return (
    <>
      <div className="presence-preview card">
        <PokeFace size="lg" frame={frame} />
        <p className="hint-line">点脸打个招呼；称呼与皮肤在下方。</p>
      </div>
      <PersonaNameField />
      <FaceSkinCard />
      <ThemeCard />
      <PreviewPane />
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
      <ActionRow
        onReport={(md) => {
          setReport({ open: true, md });
        }}
      />
      <MemoryOverview />
      <ReportDialog
        open={report.open}
        md={report.md}
        onClose={() => setReport({ open: false, md: null })}
      />
    </>
  );
}
