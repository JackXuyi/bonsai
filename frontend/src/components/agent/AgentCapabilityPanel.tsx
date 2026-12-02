"use client";

// 设置 → 能力：目录 | MCP | Skill（plan-capability-market/v1）。
import { useCallback, useEffect, useState } from "react";
import { useRouter, useSearchParams } from "next/navigation";
import { MarketSection, type AgentCapabilityTab } from "@/components/agent/MarketSection";
import { McpSection } from "@/components/agent/McpSection";
import { SkillSection } from "@/components/agent/SkillSection";
function parseTab(raw: string | null): AgentCapabilityTab {
  if (raw === "mcp" || raw === "skill" || raw === "catalog") return raw;
  return "catalog";
}

export function AgentCapabilityPanel() {
  const params = useSearchParams();
  const router = useRouter();
  const [tab, setTab] = useState<AgentCapabilityTab>(() => parseTab(params.get("tab")));
  const highlight = params.get("highlight");

  useEffect(() => {
    setTab(parseTab(params.get("tab")));
  }, [params]);

  const go = useCallback(
    (next: AgentCapabilityTab, localId?: string) => {
      setTab(next);
      const q = new URLSearchParams();
      q.set("section", "agent");
      q.set("tab", next);
      if (localId) q.set("highlight", localId);
      router.replace(`/settings?${q.toString()}`, { scroll: false });
    },
    [router],
  );

  useEffect(() => {
    if (!highlight) return;
    const t = window.setTimeout(() => {
      const el = document.querySelector(`[data-capability-id="${CSS.escape(highlight)}"]`);
      el?.scrollIntoView({ block: "nearest", behavior: "smooth" });
    }, 80);
    return () => window.clearTimeout(t);
  }, [highlight, tab]);

  return (
    <>
      <div
        className="agent-row-actions"
        role="tablist"
        aria-label="能力子页"
        style={{ marginBottom: 12, flexWrap: "wrap", gap: 8 }}
      >
        {(
          [
            ["catalog", "目录"],
            ["mcp", "MCP"],
            ["skill", "Skill"],
          ] as const
        ).map(([id, label]) => (
          <button
            key={id}
            type="button"
            role="tab"
            aria-selected={tab === id}
            className={tab === id ? "btn" : "btn-ghost"}
            onClick={() => go(id)}
          >
            {label}
          </button>
        ))}
      </div>
      {tab === "catalog" && <MarketSection onManage={(t, id) => go(t, id)} />}
      {tab === "mcp" && <McpSection highlightId={highlight} />}
      {tab === "skill" && <SkillSection highlightId={highlight} />}
    </>
  );
}
