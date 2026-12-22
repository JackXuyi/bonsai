"use client";

// 感知层卡：总开关 + 子源 + P2-4 窗口标题白名单 / 教名词。
import { useCallback, useEffect, useState } from "react";
import { PolicyControlRow } from "@/components/agent/PolicyControlRow";
import {
  ConnectorOffHint,
  ConnectorStatus,
  type ConnectorStatusTone,
} from "@/components/tools/ConnectorStatus";
import { Badge } from "@/components/ui/Badge";
import { Button } from "@/components/ui/Button";
import { CardHead } from "@/components/ui/CardHead";
import { Input } from "@/components/ui/Input";
import { Toggle } from "@/components/ui/Toggle";
import { perceptionGetConfig, perceptionSetConfig, perceptionStatus } from "@/lib/commands";
import { inTauri } from "@/lib/tauriInvoke";
import { toast, useUiStore } from "@/lib/stores/uiStore";
import type { PerceptionConfig, TaughtNoun } from "@/lib/types";
import { cn } from "@/lib/cn";
import { uiCard } from "@/lib/uiText";

function fmtIdle(secs: number) {
  if (!Number.isFinite(secs) || secs > 24 * 3600) return "未知";
  if (secs < 60) return "刚刚动过";
  const min = Math.floor(secs / 60);
  if (min < 60) return `空闲 ${min} 分钟`;
  return `空闲 ${Math.floor(min / 60)} 小时 ${min % 60} 分`;
}

function normalizeCfg(raw: PerceptionConfig): PerceptionConfig {
  return {
    enabled: !!raw.enabled,
    clipboard: !!raw.clipboard,
    active_app: !!raw.active_app,
    downloads: !!raw.downloads,
    window_title: !!raw.window_title,
    title_allowlist: raw.title_allowlist ?? [],
    taught_nouns: raw.taught_nouns ?? [],
  };
}

export function PerceptionCard({ active }: { active: boolean }) {
  const setToolResult = useUiStore((s) => s.setToolResult);
  const [cfg, setCfg] = useState<PerceptionConfig | null>(null);
  const [frontApp, setFrontApp] = useState<string | undefined>();
  const [frontTitle, setFrontTitle] = useState<string | null | undefined>();
  const [line, setLine] = useState("感知层未开启");
  const [tone, setTone] = useState<ConnectorStatusTone>("muted");
  const [dotOn, setDotOn] = useState(false);
  const [needle, setNeedle] = useState("");
  const [nounLabel, setNounLabel] = useState("");
  const [loaded, setLoaded] = useState(false);

  const refreshStatus = useCallback(async () => {
    if (!inTauri) {
      setLine("浏览器预览模式：后端未连接");
      setTone("muted");
      setDotOn(false);
      setLoaded(true);
      return;
    }
    try {
      const s = await perceptionStatus();
      setFrontApp(s.front_app);
      setFrontTitle(s.front_title);
      if (!s.enabled) {
        setLine("感知层未开启（默认关闭）");
        setTone("muted");
        setDotOn(false);
        return;
      }
      const parts = [fmtIdle(s.idle_secs ?? NaN)];
      if (s.front_app) parts.push(`前台 ${s.front_app}`);
      if (s.front_title) parts.push(`窗口 ${s.front_title}`);
      setLine(parts.join(" · "));
      setTone("ok");
      setDotOn(true);
    } catch {
      setLine("感知状态读取失败");
      setTone("danger");
      setDotOn(false);
    } finally {
      setLoaded(true);
    }
  }, []);

  const loadConfig = useCallback(async () => {
    if (!inTauri) return;
    try {
      setCfg(normalizeCfg(await perceptionGetConfig()));
    } catch {
      /* perception state not ready yet — the poll below will retry */
    }
  }, []);

  useEffect(() => {
    if (active) void refreshStatus();
  }, [active, refreshStatus]);

  useEffect(() => {
    void loadConfig();
    void refreshStatus();
    const t = setInterval(() => void refreshStatus(), 15000);
    return () => clearInterval(t);
  }, [loadConfig, refreshStatus]);

  async function save(next: PerceptionConfig, masterFlip?: boolean) {
    const normalized = normalizeCfg(next);
    setCfg(normalized);
    if (masterFlip !== undefined) {
      toast(
        masterFlip ? "感知层已开启 · 原文不出机器" : "感知层已关闭"
      );
    }
    if (!inTauri) return;
    try {
      await perceptionSetConfig(normalized);
    } catch (err) {
      setToolResult({ title: "感知设置保存失败", text: String(err) });
      toast("感知设置没存上");
    }
    void refreshStatus();
  }

  const enabled = !!cfg?.enabled;
  const off = !enabled;
  const windowOn = !!cfg?.window_title;
  const allowlist = cfg?.title_allowlist ?? [];
  const nouns = cfg?.taught_nouns ?? [];

  function addFrontToAllowlist() {
    if (!cfg || !frontApp?.trim()) {
      toast("还没有读到前台应用");
      return;
    }
    const name = frontApp.trim();
    if (allowlist.some((a) => a.toLowerCase() === name.toLowerCase())) {
      toast("已在白名单里");
      return;
    }
    void save({ ...cfg, title_allowlist: [...allowlist, name] });
  }

  function removeAllowlisted(name: string) {
    if (!cfg) return;
    void save({
      ...cfg,
      title_allowlist: allowlist.filter((a) => a !== name),
    });
  }

  function addTaughtNoun() {
    if (!cfg) return;
    const n = needle.trim();
    const l = nounLabel.trim();
    if (!n || !l) {
      toast("填写匹配词和粗标签");
      return;
    }
    const next: TaughtNoun[] = [
      ...nouns.filter((x) => x.needle.toLowerCase() !== n.toLowerCase()),
      { needle: n, label: l },
    ];
    void save({ ...cfg, taught_nouns: next });
    setNeedle("");
    setNounLabel("");
  }

  function removeTaught(n: string) {
    if (!cfg) return;
    void save({
      ...cfg,
      taught_nouns: nouns.filter((x) => x.needle !== n),
    });
  }

  return (
    <section className={uiCard} data-testid="perception-card">
      <CardHead
        title="感知层"
        sub="默认关闭 · 原文不出机器"
        action={
          <Toggle
            variant="master"
            title="总开关"
            label="总开关"
            srLabel="开启感知层"
            checked={enabled}
            disabled={!loaded && inTauri}
            onCheckedChange={(on) =>
              void save(
                {
                  enabled: on,
                  clipboard: !!cfg?.clipboard,
                  active_app: !!cfg?.active_app,
                  downloads: !!cfg?.downloads,
                  window_title: !!cfg?.window_title,
                  title_allowlist: allowlist,
                  taught_nouns: nouns,
                },
                on
              )
            }
          />
        }
      />

      {!enabled ? (
        <ConnectorOffHint>
          打开总开关后可选择子源；原文仅本地处理。
        </ConnectorOffHint>
      ) : null}

      <div
        className={cn(
          "flex flex-col gap-3",
          off &&
            "pointer-events-none rounded-[8px] border border-dashed border-line-soft px-2.5 py-2 opacity-[0.55] [background:repeating-linear-gradient(-45deg,transparent,transparent_6px,color-mix(in_srgb,var(--ink)_3%,transparent)_6px,color-mix(in_srgb,var(--ink)_3%,transparent)_7px)]"
        )}
        aria-disabled={off || undefined}
        data-testid="perception-depend-block"
      >
        <PolicyControlRow
          label="剪贴板"
          hint={off ? "先打开上面的开关" : undefined}
        >
          <Toggle
            checked={!!cfg?.clipboard}
            disabled={off || !loaded}
            onCheckedChange={(on) => cfg && void save({ ...cfg, clipboard: on })}
          />
        </PolicyControlRow>

        <PolicyControlRow
          label="前台应用"
          hint={off ? "先打开上面的开关" : undefined}
        >
          <Toggle
            checked={!!cfg?.active_app}
            disabled={off || !loaded}
            onCheckedChange={(on) =>
              cfg && void save({ ...cfg, active_app: on })
            }
          />
        </PolicyControlRow>

        <PolicyControlRow
          label="下载目录"
          hint={off ? "先打开上面的开关" : undefined}
        >
          <Toggle
            checked={!!cfg?.downloads}
            disabled={off || !loaded}
            onCheckedChange={(on) => cfg && void save({ ...cfg, downloads: on })}
          />
        </PolicyControlRow>

        <PolicyControlRow
          label="窗口标题（白名单）"
          hint={off ? "先打开上面的开关" : undefined}
        >
          <Toggle
            checked={windowOn}
            disabled={off || !loaded}
            onCheckedChange={(on) =>
              cfg && void save({ ...cfg, window_title: on })
            }
          />
        </PolicyControlRow>

        {windowOn && !off ? (
          <div className="flex flex-col gap-3">
            <PolicyControlRow
              label="窗口标题白名单"
              hint="仅勾选的 App 会记窗口粗标签；未勾选的 App 事件里没有窗口信息。可能需要「屏幕录制」权限才能读到标题。"
            >
              <Button
                variant="secondary"
                size="xs"
                onClick={addFrontToAllowlist}
              >
                加入当前前台{frontApp ? `（${frontApp}）` : ""}
              </Button>
              {allowlist.length > 0 ? (
                <ul
                  className="m-0 flex w-full list-none flex-wrap items-center gap-1.5 p-0 min-[560px]:justify-end"
                  aria-label="窗口标题白名单应用"
                >
                  {allowlist.map((name) => (
                    <li key={name} className="max-w-full">
                      <Badge className="max-w-full !pl-2 !pr-1 !text-ink">
                        <span className="min-w-0 truncate" title={name}>
                          {name}
                        </span>
                        <button
                          type="button"
                          className="inline-flex h-4 w-4 shrink-0 appearance-none items-center justify-center rounded-[3px] border-0 bg-transparent p-0 text-[12px] leading-none text-muted hover:bg-line-soft hover:text-ink focus-visible:outline-none focus-visible:shadow-focus"
                          aria-label={`移除 ${name}`}
                          title="移除"
                          onClick={() => removeAllowlisted(name)}
                        >
                          ×
                        </button>
                      </Badge>
                    </li>
                  ))}
                </ul>
              ) : null}
            </PolicyControlRow>

            <PolicyControlRow
              label="教名词"
              hint={
                frontTitle
                  ? `标题含匹配词时，只存你给的粗标签。当前窗口粗标签：${frontTitle}`
                  : "标题含匹配词时，只存你给的粗标签。"
              }
            >
              <div className="flex w-full max-w-md flex-wrap items-center justify-end gap-2">
                <Input
                  size="sm"
                  className="!w-[min(100%,100px)]"
                  placeholder="匹配词"
                  value={needle}
                  onChange={(e) => setNeedle(e.target.value)}
                  aria-label="教名词匹配词"
                />
                <Input
                  size="sm"
                  className="!w-[min(100%,100px)]"
                  placeholder="粗标签"
                  value={nounLabel}
                  onChange={(e) => setNounLabel(e.target.value)}
                  aria-label="教名词粗标签"
                />
                <Button variant="secondary" size="xs" onClick={addTaughtNoun}>
                  教给盆栽
                </Button>
              </div>
              {nouns.length > 0 ? (
                <ul className="m-0 flex w-full list-none flex-col items-stretch gap-1 p-0 min-[560px]:items-end">
                  {nouns.map((n) => (
                    <li
                      key={n.needle}
                      className="flex min-w-0 max-w-full items-center justify-end gap-2 py-0.5"
                    >
                      <span className="min-w-0 truncate text-right text-xs text-ink">
                        「{n.needle}」→ {n.label}
                      </span>
                      <Button
                        variant="ghost"
                        size="xs"
                        onClick={() => removeTaught(n.needle)}
                      >
                        删除
                      </Button>
                    </li>
                  ))}
                </ul>
              ) : null}
            </PolicyControlRow>
          </div>
        ) : null}
      </div>

      <ConnectorStatus tone={dotOn ? "ok" : tone} dot>
        {line}
      </ConnectorStatus>
    </section>
  );
}
