"use client";

// 文件卡（P3-2 + v2/v3 + task-delivery M0）：默认开启，至少挂应用工作区；
// 用户目录仍逐个添加（系统选择器）。工作区新建免问；用户目录写/删/改走 Ask。
import { useCallback, useEffect, useState } from "react";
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
  const [shellOn, setShellOn] = useState(false);
  const [dayCounts, setDayCounts] = useState<DayFsCounts | null>(null);
  const windowShownAt = useUiStore((s) => s.windowShownAt);
  const sessionId = useSessionStore((s) => s.currentId);
  const sessions = useSessionStore((s) => s.list);
  const loadSessions = useSessionStore((s) => s.load);
  const workspace = sessions.find((s) => s.id === sessionId)?.workspace ?? "";

  const refresh = useCallback(async () => {
    if (!inTauri) {
      setLine("浏览器预览模式：后端未连接");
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
    }
  }, []);

  useEffect(() => {
    if (!st) return;
    if (!st.enabled) {
      setLine("文件工具已关闭");
      return;
    }
    const ws = st.app_workspace ? "应用工作区已就绪" : "应用工作区";
    const dayBit =
      dayCounts && (dayCounts.writes > 0 || dayCounts.reads > 0)
        ? ` · 今日写 ${dayCounts.writes} / 读 ${dayCounts.reads}`
        : "";
    if (st.roots.length === 0) {
      setLine(`${ws} · 未另授权用户目录（可选添加）${dayBit}`);
      return;
    }
    setLine(
      `${ws} · 另授权 ${st.roots.length} 个目录 · 用户目录变更前询问${dayBit}`
    );
  }, [st, dayCounts]);

  useEffect(() => {
    if (active) refresh();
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
    if (!picked) return; // 用户取消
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

  return (
    <section className="card" data-testid="file-card">
      <div className="card-head">
        <div className="card-titles">
          <p className="card-title">文件</p>
          <p className="card-sub">默认应用工作区可写；用户目录需授权 · 可读 PDF 文本层 · 删目录不做 · 用户目录变更每次询问</p>
        </div>
        <label className="tgl tgl-master" title="总开关">
          <span className="master-label">总开关</span>
          <input
            type="checkbox"
            checked={enabled}
            onChange={(e) => toggleEnabled(e.target.checked)}
          />
          <span className="track">
            <span className="knob" />
          </span>
          <span className="sr-only">开启文件工具</span>
        </label>
      </div>

      <div className={`subs${enabled ? "" : " off"}`}>
        <p className="row-label">
          允许读写的目录（逐个添加，随时可删）
        </p>
        {roots.map((path) => (
          <div className="row" key={path}>
            <span className="row-label truncate max-w-full" title={path}>
              {path}
            </span>
            <button
              className="ob-btn cal-btn"
              onClick={() => removeRoot(path)}
              data-testid={`remove-root-${roots.indexOf(path)}`}
            >
              移除
            </button>
          </div>
        ))}
        {canAdd && (
          <div className="row">
            <button
              className="ob-btn cal-btn"
              onClick={addRoot}
              data-testid="add-root"
            >
              + 添加目录…
            </button>
          </div>
        )}
        <p className="row-label">
          ⚠️ 范围越大的目录风险越大，建议只给子目录
        </p>
        <label className="row">
          <span className="row-label">读取内容发送云端总结</span>
          <span className="tgl">
            <input
              type="checkbox"
              checked={!!st?.cloud_read}
              disabled={!enabled}
              onChange={(e) => toggleCloudRead(e.target.checked)}
            />
            <span className="track">
              <span className="knob" />
            </span>
          </span>
        </label>
        <p className="row-label">
          关闭后：模型只知道文件存在，正文只在界面里看，不出这台电脑。可读文本与
          PDF 文本层；扫描件不支持 OCR
        </p>
      </div>

      <p className="status-line">{line}</p>
      <label className="row">
        <span className="row-label">本会话工作目录</span>
        <select
          aria-label="本会话工作目录"
          value={workspace || ""}
          disabled={!inTauri || roots.length === 0}
          onChange={(e) => {
            const next = e.target.value;
            void sessionSetWorkspace(sessionId, next || null)
              .then(() => loadSessions())
              .catch((err) => toast(errText(err)));
          }}
        >
          <option value="">未选择（文件工具仍覆盖全部授权目录）</option>
          {roots.map((root) => (
            <option key={root} value={root}>
              {root}
            </option>
          ))}
        </select>
      </label>
      <label className="row">
        <span className="row-label">在工作目录里运行命令</span>
        <span className="tgl">
          <input
            type="checkbox"
            checked={shellOn}
            disabled={!inTauri}
            onChange={(e) => {
              const on = e.target.checked;
              void shellSetEnabled(on)
                .then(setShellOn)
                .catch(() => toast("命令开关设置失败"));
            }}
          />
          <span className="track">
            <span className="knob" />
          </span>
        </span>
      </label>
      <p className="row-label">
        默认关闭。打开后只在已选工作目录里执行 argv，不经过 shell，每次都询问。
      </p>
    </section>
  );
}
