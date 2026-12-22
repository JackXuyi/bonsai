"use client";

// 设置页 · 日志卡（spec-m4 §4B）：应用日志 / sidecar 日志双源，
// 尾部 200 行等宽深色渲染 + 打开目录。只读——日志不是给人编辑的。
import { useState } from "react";
import { Button } from "@/components/ui/Button";
import { IconButton } from "@/components/ui/IconButton";
import { CardHead } from "@/components/ui/CardHead";
import { debugOpenLogDir } from "@/lib/commands";
import { classifyLine } from "@/lib/logLines";
import { useLogsPolling } from "@/hooks/useLogsPolling";
import type { LogFile } from "@/lib/types";
import { uiCard } from "@/lib/uiText";
import {
  logBox,
  logDirBtn,
  logEmpty,
  logLevel,
  logTabBtn,
  logTabs,
  logTabsSpacer,
} from "./settingsClasses";

const TABS: { id: LogFile; label: string }[] = [
  { id: "app_log", label: "应用日志" },
  { id: "sidecar_log", label: "sidecar 日志" },
];

export function LogsCard() {
  const [file, setFile] = useState<LogFile>("app_log");
  const { rows, loading, refresh } = useLogsPolling(file);

  return (
    <div className={uiCard}>
      <CardHead title="日志" sub="本地落盘 · 尾部 200 行" />

      <div className={logTabs} role="tablist" aria-label="日志来源">
        {TABS.map((t) => (
          <button
            key={t.id}
            type="button"
            role="tab"
            aria-selected={file === t.id}
            className={logTabBtn(file === t.id)}
            onClick={() => setFile(t.id)}
          >
            {t.label}
          </button>
        ))}
        <span className={logTabsSpacer} />
        <Button
          variant="ghost"
          size="sm"
          className={logDirBtn}
          onClick={() => void debugOpenLogDir()}
        >
          打开目录
        </Button>
      </div>

      <div className={logBox} data-testid="logbox">
        {rows.length === 0 ? (
          <div className={logEmpty}>{loading ? "读取中…" : "暂无日志"}</div>
        ) : (
          rows.map((line, i) => (
            <div key={i} className={logLevel(classifyLine(line))}>
              {line}
            </div>
          ))
        )}
      </div>

      <IconButton
        label="刷新"
        icon="refresh"
        onClick={() => void refresh()}
      />
    </div>
  );
}
