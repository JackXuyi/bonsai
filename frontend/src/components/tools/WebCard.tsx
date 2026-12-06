"use client";

// Web 检索卡（P3-3，plan-web.md §3.7）：只有总开关一个状态（web 无授权
// 列表、无目录管理）。默认关——搜索词会发给搜索引擎、网页内容会发给云端
// 模型，开启是知情选择；断网/失败一律结构化报错，阿盆不会编造搜索结果。
import { useCallback, useEffect, useState } from "react";
import {
  ConnectorOffHint,
  ConnectorStatus,
  type ConnectorStatusTone,
} from "@/components/tools/ConnectorStatus";
import { CardHead } from "@/components/ui/CardHead";
import { Toggle } from "@/components/ui/Toggle";
import { webSetConfig, webStatus } from "@/lib/commands";
import { inTauri } from "@/lib/tauriInvoke";
import { toast, useUiStore } from "@/lib/stores/uiStore";
import type { WebStatus } from "@/lib/types";
import { cn } from "@/lib/cn";
import { uiCard, hintLine } from "@/lib/uiText";

export function WebCard({ active }: { active: boolean }) {
  const [st, setSt] = useState<WebStatus | null>(null);
  const [line, setLine] = useState("Web 检索未开启");
  const [tone, setTone] = useState<ConnectorStatusTone>("muted");
  const [loaded, setLoaded] = useState(false);
  const windowShownAt = useUiStore((s) => s.windowShownAt);

  const refresh = useCallback(async () => {
    if (!inTauri) {
      setLine("浏览器预览模式：后端未连接");
      setTone("muted");
      setLoaded(true);
      return;
    }
    try {
      setSt(await webStatus());
    } catch {
      setLine("Web 检索状态读取失败");
      setTone("danger");
    } finally {
      setLoaded(true);
    }
  }, []);

  useEffect(() => {
    if (!st) return;
    if (st.enabled) {
      setLine("已开启 · 可以搜索网页、读取网页正文并总结");
      setTone("ok");
    } else {
      setLine("Web 检索未开启（默认关闭）");
      setTone("muted");
    }
  }, [st]);

  useEffect(() => {
    if (active) void refresh();
  }, [active, refresh, windowShownAt]);

  async function toggleEnabled(on: boolean) {
    if (!inTauri) return;
    try {
      setSt(await webSetConfig({ enabled: on }));
    } catch {
      toast("Web 检索设置失败");
    }
  }

  const enabled = !!st?.enabled;

  return (
    <section className={uiCard} data-testid="web-card">
      <CardHead
        title="Web 检索"
        sub="搜索网页 · 读取正文 · 总结引用"
        action={
          <Toggle
            variant="master"
            title="总开关"
            label="总开关"
            srLabel="开启 Web 检索"
            checked={enabled}
            disabled={!loaded && inTauri}
            onCheckedChange={toggleEnabled}
          />
        }
      />

      {!enabled ? (
        <ConnectorOffHint>
          打开后搜索词会发往搜索引擎，网页内容会发往已配置的云端模型。
        </ConnectorOffHint>
      ) : null}

      <div
        className={cn(
          "flex flex-col gap-2",
          !enabled && "pointer-events-none opacity-40"
        )}
      >
        <p className={cn(hintLine, "m-0")}>
          搜索词会发送给搜索引擎；网页内容会发送给已配置的云端模型（如
          DeepSeek）用于总结。断网或失败会明说，不会编造搜索结果；内容不进记忆。
        </p>
      </div>

      <ConnectorStatus tone={tone}>{line}</ConnectorStatus>
    </section>
  );
}
