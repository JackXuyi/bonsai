"use client";

// 文件卡（P3-2 + v2/v3 + task-delivery M0）：默认开启，至少挂应用工作区；
// 用户目录仍逐个添加（系统选择器）。工作区新建免问；用户目录写/删/改走 Ask。
import { useCallback, useEffect, useState } from "react";
import { PolicyControlRow } from "@/components/agent/PolicyControlRow";
import {
  ConnectorGroupLabel,
  ConnectorOffHint,
  ConnectorStatus,
  type ConnectorStatusTone,
} from "@/components/tools/ConnectorStatus";
import { Button } from "@/components/ui/Button";
import { IconButton } from "@/components/ui/IconButton";
import { CardHead } from "@/components/ui/CardHead";
import { Select } from "@/components/ui/Select";
import { Toggle } from "@/components/ui/Toggle";
import {
  artifactDayCounts,
  fsPickDirectory,
  fsRootAdd,
  fsRootRemove,
  fsSetConfig,
  fsStatus,
  sessionSetWorkspace,
  shellSetEnabled,
  shellStatus,
} from "@/lib/commands";
import { inTauri } from "@/lib/tauriInvoke";
import { toast, useUiStore } from "@/lib/stores/uiStore";
import { useSessionStore } from "@/lib/stores/sessionStore";
import type { DayFsCounts, FsStatus } from "@/lib/types";
import { cn } from "@/lib/cn";
import { uiCard, hintLine } from "@/lib/uiText";

/** 后端 MAX_ROOTS = 5（plan §7-1）；前端提前拦，少一次无效往返。 */
const MAX_ROOTS = 5;

/** 错误形如 "fs_roots_max:最多 5 个目录" —— 剥掉 code 只留人话。 */
function errText(e: unknown): string {
  const raw = e instanceof Error ? e.message : String(e);
  return raw.includes(":") ? raw.split(":").slice(1).join(":") : raw;
}

export function FileCard({ active }: { active: boolean }) {
  const [st, setSt] = useState<FsStatus | null>(null);
  const [line, setLine] = useState("文件工具未开启");
  const [tone, setTone] = useState<ConnectorStatusTone>("muted");
  const [shellOn, setShellOn] = useState(false);
  const [dayCounts, setDayCounts] = useState<DayFsCounts | null>(null);
  const [loaded, setLoaded] = useState(false);
  const windowShownAt = useUiStore((s) => s.windowShownAt);
  const sessionId = useSessionStore((s) => s.currentId);
  const sessions = useSessionStore((s) => s.list);
  const loadSessions = useSessionStore((s) => s.load);
  const workspace = sessions.find((s) => s.id === sessionId)?.workspace ?? "";

  const refresh = useCallback(async () => {
    if (!inTauri) {
      setLine("浏览器预览模式：后端未连接");
      setTone("muted");
      setLoaded(true);
      return;
    }
    try {
      setSt(await fsStatus());
      setShellOn(await shellStatus());
      try {
        setDayCounts(await artifactDayCounts());
      } catch {
        setDayCounts(null);
      }
    } catch {
      setLine("文件工具状态读取失败");
      setTone("danger");
    } finally {
      setLoaded(true);
    }
  }, []);

  useEffect(() => {
    if (!st) return;
    if (!st.enabled) {
      setLine("文件工具已关闭");
      setTone("muted");
      return;
    }
    const ws = st.app_workspace ? "应用工作区已就绪" : "应用工作区";
    const dayBit =
      dayCounts && (dayCounts.writes > 0 || dayCounts.reads > 0)
        ? ` · 今日写 ${dayCounts.writes} / 读 ${dayCounts.reads}`
        : "";
    if (st.roots.length === 0) {
      setLine(`${ws} · 未另授权用户目录（可选添加）${dayBit}`);
      setTone("ok");
      return;
    }
    setLine(
      `${ws} · 另授权 ${st.roots.length} 个目录 · 用户目录变更前询问${dayBit}`
    );
    setTone("ok");
  }, [st, dayCounts]);

  useEffect(() => {
    if (active) void refresh();
  }, [active, refresh, windowShownAt]);

  async function toggleEnabled(on: boolean) {
    if (!inTauri) return;
    try {
      setSt(await fsSetConfig({ enabled: on }));
    } catch {
      toast("文件工具设置失败");
    }
  }

  async function toggleCloudRead(on: boolean) {
    if (!inTauri) return;
    try {
      setSt(await fsSetConfig({ cloud_read: on }));
    } catch {
      toast("设置失败");
    }
  }

  async function addRoot() {
    if (!inTauri) return;
    let picked: string | null = null;
    try {
      picked = await fsPickDirectory();
    } catch {
      toast("目录选择器打不开");
      return;
    }
    if (!picked) return;
    try {
      setSt(await fsRootAdd(picked));
    } catch (e) {
      toast(errText(e));
    }
  }

  async function removeRoot(path: string) {
    if (!inTauri) return;
    try {
      setSt(await fsRootRemove(path));
    } catch (e) {
      toast(errText(e));
    }
  }

  const enabled = !!st?.enabled;
  const roots = st?.roots ?? [];
  const canAdd = enabled && roots.length < MAX_ROOTS;
  const masterDisabled = !loaded && inTauri;

  return (
    <section className={uiCard} data-testid="file-card">
      <CardHead
        title="文件"
        sub="应用工作区默认可写；用户目录需授权，变更前询问"
        action={
          <Toggle
            variant="master"
            title="总开关"
            label="总开关"
            srLabel="开启文件工具"
            checked={enabled}
            disabled={masterDisabled}
            onCheckedChange={toggleEnabled}
          />
        }
      />

      {!enabled ? (
        <ConnectorOffHint>
          打开总开关后可授权用户目录，并配置本会话工作目录与命令。
        </ConnectorOffHint>
      ) : null}

      <div
        className={cn(
          "flex flex-col gap-3",
          !enabled && "pointer-events-none opacity-40"
        )}
      >
        <PolicyControlRow
          label="允许读写的用户目录"
          hint="范围越大风险越高，建议只给需要的子目录。"
        >
          {roots.length === 0 ? (
            <p className={cn(hintLine, "m-0 min-[560px]:text-right")}>
              尚未添加。应用工作区仍可用；需要读写用户文件时再添加。
            </p>
          ) : (
            <ul className="m-0 flex w-full list-none flex-col items-stretch gap-1 p-0 min-[560px]:items-end">
              {roots.map((path, i) => (
                <li
                  key={path}
                  className="flex min-w-0 max-w-full items-center justify-end gap-2 border-0 bg-transparent py-0.5"
                >
                  <span
                    className="min-w-0 truncate text-right font-mono text-xs text-ink"
                    title={path}
                  >
                    {path}
                  </span>
                  <IconButton
                    label={`移除 ${path}`}
                    icon="trash"
                    variant="secondary"
                    size="xs"
                    onClick={() => removeRoot(path)}
                    data-testid={`remove-root-${i}`}
                  />
                </li>
              ))}
            </ul>
          )}
          {canAdd ? (
            <Button
              variant="secondary"
              size="xs"
              onClick={addRoot}
              data-testid="add-root"
            >
              + 添加目录…
            </Button>
          ) : null}
        </PolicyControlRow>

        <PolicyControlRow
          label="读取内容发送云端总结"
          hint="关闭后：模型只知道文件存在，正文只在界面里看，不出这台电脑。可读文本与 PDF 文本层；扫描件不支持 OCR。"
        >
          <Toggle
            checked={!!st?.cloud_read}
            disabled={!enabled || !loaded}
            onCheckedChange={toggleCloudRead}
          />
        </PolicyControlRow>

        <div className="flex flex-col gap-2.5">
          <ConnectorGroupLabel>本会话</ConnectorGroupLabel>
          <PolicyControlRow
            label="工作目录"
            hint={
              roots.length === 0
                ? "先添加授权目录后才能选择；未选时文件工具仍覆盖全部授权目录。"
                : undefined
            }
          >
            <Select
              size="sm"
              className="!w-[min(100%,280px)]"
              aria-label="本会话工作目录"
              value={workspace || ""}
              disabled={!inTauri || roots.length === 0}
              onChange={(e) => {
                const next = e.target.value;
                void sessionSetWorkspace(sessionId, next || null)
                  .then(() => loadSessions())
                  .catch((err) => toast(errText(err)));
              }}
              options={[
                {
                  value: "",
                  label: "未选择（覆盖全部授权目录）",
                },
                ...roots.map((root) => ({ value: root, label: root })),
              ]}
            />
          </PolicyControlRow>

          <PolicyControlRow
            label="在工作目录里运行命令"
            hint="默认关闭。仅在已选工作目录执行 argv，不经 shell，每次询问。"
          >
            <Toggle
              checked={shellOn}
              disabled={!inTauri || !loaded}
              onCheckedChange={(on) => {
                void shellSetEnabled(on)
                  .then(setShellOn)
                  .catch(() => toast("命令开关设置失败"));
              }}
            />
          </PolicyControlRow>
        </div>
      </div>

      <ConnectorStatus tone={tone}>{line}</ConnectorStatus>
    </section>
  );
}
