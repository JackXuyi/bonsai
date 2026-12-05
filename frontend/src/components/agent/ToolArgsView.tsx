"use client";

// 工具参数可读展示：授权条 / 审计 / 追踪共用（M5：对齐 antd 密度，Tailwind）。
import { parseToolArgLines } from "@/lib/formatToolArgs";
import { cn } from "@/lib/cn";

export function ToolArgsView({
  raw,
  className,
}: {
  raw: string;
  className?: string;
}) {
  const lines = parseToolArgLines(raw);
  if (lines.length === 0) return null;

  const allPlain = lines.every((l) => !l.key);
  if (allPlain) {
    return (
      <pre
        className={cn(
          "m-0 max-h-40 overflow-auto whitespace-pre-wrap break-all rounded-[6px] border border-solid border-line-soft bg-bg-sunk px-2 py-1.5 font-mono text-xs leading-relaxed text-ink",
          className
        )}
      >
        {raw}
      </pre>
    );
  }

  return (
    <dl
      className={cn(
        "m-0 grid grid-cols-[minmax(4.5rem,auto)_1fr] gap-x-2 gap-y-0.5 rounded-[6px] border border-solid border-line-soft bg-bg-sunk px-2 py-1.5 text-xs leading-snug",
        className
      )}
      data-testid="tool-args"
    >
      {lines.map((line, i) => (
        <div key={`${line.key ?? "v"}-${i}`} className="contents">
          {line.key ? (
            <dt className="m-0 shrink-0 font-medium text-muted">{line.key}</dt>
          ) : (
            <dt className="m-0" />
          )}
          <dd className="m-0 min-w-0 break-all font-mono text-ink">{line.value}</dd>
        </div>
      ))}
    </dl>
  );
}
