"use client";

// 日历卡（旧 calendar 段）：只读、默认关。开关拨开才触发系统授权弹窗——
// 首次启动就弹会被拒，而 macOS 的拒绝是粘性的。卡片只报计数，不显示标题。
import { useCallback, useEffect, useState } from "react";
import { PolicyControlRow } from "@/components/agent/PolicyControlRow";
import {
  ConnectorOffHint,
  ConnectorStatus,
  type ConnectorStatusTone,
} from "@/components/tools/ConnectorStatus";
import { Button } from "@/components/ui/Button";
import { CardHead } from "@/components/ui/CardHead";
import { InlineAlert } from "@/components/ui/InlineAlert";
import { Toggle } from "@/components/ui/Toggle";
import {
  calendarClearCache,
  calendarOpenSettings,
  calendarRequestAccess,
  calendarSetConfig,
  calendarStatus,
} from "@/lib/commands";
import { inTauri } from "@/lib/tauriInvoke";
import { toast, useUiStore } from "@/lib/stores/uiStore";
import type { CalendarStatus } from "@/lib/types";
import { cn } from "@/lib/cn";
import { uiCard } from "@/lib/uiText";

const CAL_ACCESS_TEXT: Record<string, string> = {
  full: "已授权",
  denied: "权限被拒（只能去系统设置里改）",
  restricted: "被系统限制",
  write_only: "只给了「添加日程」权限，读不了",
  not_determined: "还没授权",
};

function openCalendarSettings() {
  if (!inTauri) return;
  calendarOpenSettings().catch(() =>
    toast("请到「系统设置 · 隐私与安全性 · 日历」里打开")
  );
}

export function CalendarCard({ active }: { active: boolean }) {
  const [st, setSt] = useState<CalendarStatus | null>(null);
  const [line, setLine] = useState("日历未开启");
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
      setSt(await calendarStatus());
    } catch {
      setLine("日历状态读取失败");
      setTone("danger");
    } finally {
      setLoaded(true);
    }
  }, []);

  useEffect(() => {
    if (!st) return;
    if (!st.enabled) {
      setLine("日历未开启（默认关闭）");
      setTone("muted");
      return;
    }
    if (!st.can_read) {
      setLine("看不到日程，先授权");
      setTone("warn");
      return;
    }
    const bits: string[] = [];
    if (st.next) {
      const t = new Date(st.next.start_at);
      bits.push(
        `下一个 ${t.toLocaleTimeString("zh-CN", { hour: "2-digit", minute: "2-digit" })} ${st.next.title}`
      );
    } else {
      bits.push("接下来没安排");
    }
    bits.push(
      `今天读 ${st.today_reads ?? 0} 次 · 提醒 ${st.today_reminds ?? 0} 次 · 创建 ${st.today_creates ?? 0} 次`
    );
    setLine(bits.join(" · "));
    setTone("ok");
  }, [st]);

  useEffect(() => {
    if (active) void refresh();
  }, [active, refresh, windowShownAt]);

  async function toggleEnabled(on: boolean) {
    if (!inTauri) return;
    try {
      const next = await calendarSetConfig({ enabled: on });
      setSt(next);
      if (on && !next.can_read) {
        setSt(await calendarRequestAccess());
      }
    } catch {
      toast("日历设置失败");
    }
  }

  async function toggleRemind(on: boolean) {
    if (!inTauri) return;
    try {
      setSt(await calendarSetConfig({ remind: on }));
    } catch {
      toast("提醒设置失败");
    }
  }

  async function toggleWrite(on: boolean) {
    if (!inTauri) return;
    try {
      setSt(await calendarSetConfig({ write: on }));
    } catch {
      toast("创建日程开关失败");
    }
  }

  async function grant() {
    if (!inTauri) return;
    const next = await calendarRequestAccess().catch(() => null);
    if (!next) {
      openCalendarSettings();
      return;
    }
    setSt(next);
    if (!next.can_read) openCalendarSettings();
  }

  async function clearCache() {
    if (!inTauri) return;
    try {
      setSt(await calendarClearCache());
      toast("日历缓存已清空");
    } catch {
      toast("清空失败");
    }
  }

  const enabled = !!st?.enabled;
  const needGrant = enabled && !st?.can_read;
  const stickyDeny =
    needGrant && (st?.access === "denied" || st?.access === "write_only");

  return (
    <section className={uiCard} data-testid="calendar-card">
      <CardHead
        title="日历"
        sub="日程不进记忆 · 创建需批准"
        action={
          <Toggle
            variant="master"
            title="总开关"
            label="总开关"
            srLabel="开启日历"
            checked={enabled}
            disabled={!loaded && inTauri}
            onCheckedChange={toggleEnabled}
          />
        }
      />

      {!enabled ? (
        <ConnectorOffHint>
          打开总开关后才会请求系统日历权限；默认关闭以免启动即弹窗。
        </ConnectorOffHint>
      ) : null}

      <div
        className={cn(
          "flex flex-col gap-3",
          !enabled && "pointer-events-none opacity-40"
        )}
      >
        <PolicyControlRow label="会前提醒">
          <Toggle
            checked={!!st?.remind}
            disabled={!enabled || !loaded}
            onCheckedChange={toggleRemind}
          />
        </PolicyControlRow>

        <PolicyControlRow
          label="允许创建日程"
          hint="云端「做」模式 · Ask 确认；需要完全访问"
        >
          <Toggle
            checked={!!st?.write}
            disabled={!enabled || !loaded}
            onCheckedChange={toggleWrite}
            srLabel="允许创建日程"
          />
        </PolicyControlRow>

        {stickyDeny ? (
          <InlineAlert>
            {CAL_ACCESS_TEXT[st?.access ?? "denied"]}。创建日程需要完全访问，请到系统设置打开。
          </InlineAlert>
        ) : null}

        <PolicyControlRow
          label="系统权限"
          hint={
            !!st?.cache_count
              ? `本地缓存 ${st.cache_count} 条`
              : undefined
          }
        >
          <div className="flex flex-wrap items-center justify-end gap-2">
            <span className="text-xs text-ink">
              {st ? CAL_ACCESS_TEXT[st.access] ?? st.access : "还没授权"}
            </span>
            {needGrant ? (
              <Button variant="secondary" size="xs" onClick={grant}>
                {stickyDeny ? "打开系统设置" : "去授权"}
              </Button>
            ) : null}
            {!!st?.cache_count ? (
              <Button variant="secondary" size="xs" onClick={clearCache}>
                清缓存
              </Button>
            ) : null}
          </div>
        </PolicyControlRow>
      </div>

      <ConnectorStatus tone={tone}>{line}</ConnectorStatus>
    </section>
  );
}
