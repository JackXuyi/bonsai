"use client";

// 设置 · MCP / Skill：页顶嵌本 kind 目录 + 本机管理（plan-capability-market v2）。
// M5：MCP「目录 / 本机 / 日志」锚点 + 折叠记忆。
import { useCallback, useEffect, useRef, useState } from "react";
import { useRouter } from "next/navigation";
import { MarketSection } from "@/components/agent/MarketSection";
import { McpSection } from "@/components/agent/McpSection";
import { SkillSection } from "@/components/agent/SkillSection";
import { Button } from "@/components/ui/Button";
import {
  SettingsPanel,
  SettingsSection,
} from "@/components/settings/SettingsShell";
import {
  settingsCapabilityHref,
  type CapabilityKind,
} from "@/lib/settingsSections";
import { readLocalFlag, writeLocalFlag } from "@/lib/uiPersist";
import { cn } from "@/lib/cn";

const FOLD_CATALOG = "bonsai.mcp.fold.catalog";
const FOLD_LOCAL = "bonsai.mcp.fold.local";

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
  const localRef = useRef<HTMLDivElement>(null);
  const [catalogOpen, setCatalogOpen] = useState(true);
  const [localOpen, setLocalOpen] = useState(true);

  useEffect(() => {
    if (kind !== "mcp") return;
    setCatalogOpen(readLocalFlag(FOLD_CATALOG, true));
    setLocalOpen(readLocalFlag(FOLD_LOCAL, true));
  }, [kind]);

  useEffect(() => {
    if (!openCatalog) return;
    setCatalogOpen(true);
    const t = window.setTimeout(() => {
      catalogRef.current?.scrollIntoView({ block: "start", behavior: "smooth" });
    }, 80);
    return () => window.clearTimeout(t);
  }, [openCatalog, kind]);

  useEffect(() => {
    if (!highlightId) return;
    setLocalOpen(true);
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
        setLocalOpen(true);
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

  function toggleCatalog() {
    setCatalogOpen((v) => {
      const next = !v;
      writeLocalFlag(FOLD_CATALOG, next);
      return next;
    });
  }

  function toggleLocal() {
    setLocalOpen((v) => {
      const next = !v;
      writeLocalFlag(FOLD_LOCAL, next);
      return next;
    });
  }

  return (
    <>
      {kind === "mcp" ? (
        <nav
          className="mb-3 flex flex-wrap items-center gap-1"
          aria-label="MCP 分区"
          data-testid="mcp-ia-nav"
        >
          <AnchorBtn
            href="#mcp-catalog"
            onClick={() => {
              setCatalogOpen(true);
              writeLocalFlag(FOLD_CATALOG, true);
              requestAnimationFrame(() =>
                catalogRef.current?.scrollIntoView({ block: "start", behavior: "smooth" })
              );
            }}
          >
            目录
          </AnchorBtn>
          <AnchorBtn
            href="#mcp-local"
            onClick={() => {
              setLocalOpen(true);
              writeLocalFlag(FOLD_LOCAL, true);
              requestAnimationFrame(() =>
                localRef.current?.scrollIntoView({ block: "start", behavior: "smooth" })
              );
            }}
          >
            本机
          </AnchorBtn>
          <AnchorBtn
            href="#mcp-logs"
            onClick={() => {
              setLocalOpen(true);
              writeLocalFlag(FOLD_LOCAL, true);
              requestAnimationFrame(() => {
                const el = document.getElementById("mcp-logs");
                el?.scrollIntoView({ block: "nearest", behavior: "smooth" });
                el?.click();
              });
            }}
          >
            日志
          </AnchorBtn>
        </nav>
      ) : null}

      <div
        ref={catalogRef}
        id="mcp-catalog"
        data-testid={`capability-catalog-${kind}`}
      >
        <SettingsSection
          title={
            kind === "mcp" ? (
              <FoldTitle open={catalogOpen} onToggle={toggleCatalog} label="从目录安装" />
            ) : (
              "从目录安装"
            )
          }
        >
          {kind !== "mcp" || catalogOpen ? (
            <SettingsPanel>
              <MarketSection kindFilter={kind} onManage={onManage} />
            </SettingsPanel>
          ) : null}
        </SettingsSection>
      </div>

      <div ref={localRef} id="mcp-local">
        <SettingsSection
          title={
            kind === "mcp" ? (
              <FoldTitle open={localOpen} onToggle={toggleLocal} label="本机 MCP" />
            ) : (
              "本机 Skill"
            )
          }
        >
          {kind === "mcp" ? (
            localOpen ? (
              <SettingsPanel>
                <McpSection highlightId={highlightId} embedded />
              </SettingsPanel>
            ) : null
          ) : (
            <SettingsPanel>
              <SkillSection highlightId={highlightId} embedded />
            </SettingsPanel>
          )}
        </SettingsSection>
      </div>
    </>
  );
}

function FoldTitle({
  open,
  onToggle,
  label,
}: {
  open: boolean;
  onToggle: () => void;
  label: string;
}) {
  return (
    <button
      type="button"
      className="inline-flex items-center gap-1.5 border-0 bg-transparent p-0 font-[inherit] text-inherit cursor-pointer"
      aria-expanded={open}
      onClick={onToggle}
    >
      <span className="select-none text-faint" aria-hidden>
        {open ? "▾" : "▸"}
      </span>
      {label}
    </button>
  );
}

function AnchorBtn({
  href,
  onClick,
  children,
}: {
  href: string;
  onClick: () => void;
  children: React.ReactNode;
}) {
  return (
    <Button
      variant="ghost"
      size="xs"
      className={cn("min-w-0")}
      onClick={(e) => {
        e.preventDefault();
        onClick();
        if (typeof window !== "undefined") {
          window.history.replaceState(null, "", href);
        }
      }}
    >
      {children}
    </Button>
  );
}
