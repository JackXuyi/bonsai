"use client";

// Skill / MCP 设置页头搜索：各 tab 共用一词，只过滤当前列表。
import { createContext, useContext, type ReactNode } from "react";

export interface SkillPaneSearchValue {
  query: string;
  setQuery: (query: string) => void;
}

const SkillPaneSearchContext = createContext<SkillPaneSearchValue>({
  query: "",
  setQuery: () => undefined,
});

export function SkillPaneSearchProvider({
  value,
  children,
}: {
  value: SkillPaneSearchValue;
  children: ReactNode;
}) {
  return (
    <SkillPaneSearchContext.Provider value={value}>
      {children}
    </SkillPaneSearchContext.Provider>
  );
}

export function useSkillPaneSearch(): SkillPaneSearchValue {
  return useContext(SkillPaneSearchContext);
}

export function skillTextMatches(
  query: string,
  parts: Array<string | null | undefined>
): boolean {
  const q = query.trim().toLowerCase();
  if (!q) return true;
  return parts.some((part) => (part ?? "").toLowerCase().includes(q));
}
