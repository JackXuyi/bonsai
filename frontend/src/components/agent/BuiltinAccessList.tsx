"use client";

// 内置工具只读列表：搜索 / 档位筛选 / 分组。
import { useMemo, useState } from "react";
import { ToolAccessRow } from "@/components/agent/ToolAccessRow";
import { CardHead } from "@/components/ui/CardHead";
import { Input } from "@/components/ui/Input";
import { Select } from "@/components/ui/Select";
import {
  BUILTIN_GROUP_LABEL,
  BUILTIN_GROUP_ORDER,
  builtinToolGroup,
  normalizeToolAccess,
  type BuiltinToolGroupId,
  type ToolAccess,
} from "@/lib/toolAccess";
import type { ToolDescriptor } from "@/lib/types";
import { cn } from "@/lib/cn";
import { hintLine } from "@/lib/uiText";

type AccessFilter = "all" | ToolAccess;

export interface BuiltinAccessListProps {
  builtins: ToolDescriptor[];
}

export function BuiltinAccessList({ builtins }: BuiltinAccessListProps) {
  const [query, setQuery] = useState("");
  const [accessFilter, setAccessFilter] = useState<AccessFilter>("all");

  const filteredBuiltins = useMemo(() => {
    const q = query.trim().toLowerCase();
    return builtins.filter((t) => {
      const access = normalizeToolAccess(t.access);
      if (accessFilter !== "all" && access !== accessFilter) return false;
      if (!q) return true;
      return (
        t.name.toLowerCase().includes(q) ||
        (t.summary || "").toLowerCase().includes(q)
      );
    });
  }, [builtins, query, accessFilter]);

  const grouped = useMemo(() => {
    const map = new Map<BuiltinToolGroupId, ToolDescriptor[]>();
    for (const id of BUILTIN_GROUP_ORDER) map.set(id, []);
    for (const t of filteredBuiltins) {
      const g = builtinToolGroup(t.name);
      map.get(g)!.push(t);
    }
    return BUILTIN_GROUP_ORDER.map((id) => ({
      id,
      label: BUILTIN_GROUP_LABEL[id],
      tools: map.get(id) ?? [],
    })).filter((g) => g.tools.length > 0);
  }, [filteredBuiltins]);

  return (
    <div>
      <CardHead
        className="mb-2"
        title="内置工具"
        action={
          <span className={hintLine}>
            {filteredBuiltins.length}
            {filteredBuiltins.length !== builtins.length
              ? ` / ${builtins.length}`
              : ""}{" "}
            个 · 随版本内置
          </span>
        }
      />
      <div className="mb-2 flex flex-wrap items-center gap-2">
        <Input
          size="sm"
          className="min-w-[140px] flex-1"
          placeholder="搜索工具名 / 说明"
          value={query}
          onChange={(e) => setQuery(e.target.value)}
          data-testid="builtin-access-search"
          aria-label="搜索内置工具"
        />
        <Select
          size="sm"
          className="w-auto min-w-[5.5rem]"
          aria-label="按档位筛选"
          value={accessFilter}
          onChange={(e) => setAccessFilter(e.target.value as AccessFilter)}
          options={[
            { value: "all", label: "全部" },
            { value: "read", label: "只读" },
            { value: "ask", label: "询问" },
            { value: "forbidden", label: "禁止" },
          ]}
        />
      </div>

      {builtins.length === 0 ? (
        <p className={cn(hintLine, "m-0")}>没有内置工具。</p>
      ) : filteredBuiltins.length === 0 ? (
        <p className={cn(hintLine, "m-0")}>没有匹配的工具。</p>
      ) : (
        <div className="flex flex-col gap-3">
          {grouped.map((g) => (
            <div key={g.id}>
              <p className="m-0 mb-1 text-[11px] font-medium tracking-wide text-muted">
                {g.label}
                <span className="ml-1.5 font-normal text-faint">{g.tools.length}</span>
              </p>
              <ul className="m-0 flex list-none flex-col gap-1.5 p-0">
                {g.tools.map((t) => (
                  <ToolAccessRow
                    key={t.name}
                    name={t.name}
                    summary={t.summary}
                    access={t.access}
                  />
                ))}
              </ul>
            </div>
          ))}
        </div>
      )}
    </div>
  );
}
