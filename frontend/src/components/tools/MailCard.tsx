"use client";

// 邮件卡（P3-1 / S2 / S4）：未读 + 草稿 + 可选发送 + 未读汇总 Job；默认关；仅 Mail.app。
import { useCallback, useEffect, useState } from "react";
import { PolicyControlRow } from "@/components/agent/PolicyControlRow";
import {
  ConnectorOffHint,
  ConnectorStatus,
  type ConnectorStatusTone,
} from "@/components/tools/ConnectorStatus";
import { Button } from "@/components/ui/Button";
import { CardHead } from "@/components/ui/CardHead";
import { Toggle } from "@/components/ui/Toggle";
import {
  jobList,
  jobSetEnabled,
  mailProbe,
  mailSetEnabled,
  mailSetSendEnabled,
  mailStatus,
} from "@/lib/commands";
import { inTauri } from "@/lib/tauriInvoke";
import { toast, useUiStore } from "@/lib/stores/uiStore";
import type { MailStatus } from "@/lib/types";
import { cn } from "@/lib/cn";
import { uiCard } from "@/lib/uiText";

const UNREAD_DIGEST_JOB = "mail_unread_digest";

export function MailCard({ active }: { active: boolean }) {
  const [st, setSt] = useState<MailStatus | null>(null);
  const [line, setLine] = useState("邮件未开启");
  const [tone, setTone] = useState<ConnectorStatusTone>("muted");
  const [probing, setProbing] = useState(false);
  const [loaded, setLoaded] = useState(false);
  const [digestOn, setDigestOn] = useState(false);
  const windowShownAt = useUiStore((s) => s.windowShownAt);

  const refresh = useCallback(async () => {
    if (!inTauri) {
      setLine("浏览器预览模式：后端未连接");
      setTone("muted");
      setLoaded(true);
      return;
    }
    try {
      setSt(await mailStatus());
      const jobs = await jobList();
      setDigestOn(!!jobs.find((j) => j.name === UNREAD_DIGEST_JOB)?.enabled);
    } catch {
      setLine("邮件状态读取失败");
      setTone("danger");
    } finally {
      setLoaded(true);
    }
  }, []);

  useEffect(() => {
    if (!st) return;
    if (!st.supported) {
      setLine("仅支持 macOS Mail.app");
      setTone("warn");
      return;
    }
    if (!st.enabled) {
      setLine("邮件未开启（默认关闭）");
      setTone("muted");
      return;
    }
    setLine(
      `已开启 · 今日读 ${st.today_reads} · 标已读 ${st.today_marks ?? 0} · 草稿 ${st.today_drafts} · 发送 ${st.today_sends ?? 0} · ${st.note}`
    );
    setTone("ok");
  }, [st]);

  useEffect(() => {
    if (active) void refresh();
  }, [active, refresh, windowShownAt]);

  async function toggleEnabled(on: boolean) {
    if (!inTauri) return;
    try {
      setSt(await mailSetEnabled(on));
    } catch {
      toast("邮件设置失败");
    }
  }

  async function toggleSend(on: boolean) {
    if (!inTauri) return;
    try {
      setSt(await mailSetSendEnabled(on));
    } catch {
      toast("发送开关失败");
    }
  }

  async function toggleDigest(on: boolean) {
    if (!inTauri) return;
    try {
      await jobSetEnabled(UNREAD_DIGEST_JOB, on);
      setDigestOn(on);
    } catch {
      toast("未读汇总开关失败");
    }
  }

  async function probe() {
    if (!inTauri || probing) return;
    setProbing(true);
    try {
      const r = await mailProbe();
      toast(`读到 ${r.count} 封未读（未读正文）`);
      await refresh();
    } catch (e) {
      toast(e instanceof Error ? e.message : String(e));
    } finally {
      setProbing(false);
    }
  }

  const enabled = !!st?.enabled;

  return (
    <section className={uiCard} data-testid="mail-card">
      <CardHead
        title="邮件（实验）"
        sub="未读 · 草稿 · 发送需批准 · 仅 Mail.app"
        action={
          <Toggle
            variant="master"
            title="总开关"
            label="总开关"
            srLabel="开启邮件"
            checked={enabled}
            disabled={!loaded && inTauri}
            onCheckedChange={toggleEnabled}
          />
        }
      />

      {!enabled ? (
        <ConnectorOffHint>
          打开总开关后可试读未读；需 Mail.app 运行并授权「自动化」。
        </ConnectorOffHint>
      ) : null}

      <div
        className={cn(
          "flex flex-col gap-3",
          !enabled && "pointer-events-none opacity-40"
        )}
      >
        <PolicyControlRow
          label="允许发送邮件"
          hint="云端「做」模式 · Ask 确认；默认关"
        >
          <Toggle
            checked={!!st?.send}
            disabled={!enabled || !loaded}
            onCheckedChange={toggleSend}
            srLabel="允许发送邮件"
          />
        </PolicyControlRow>

        <PolicyControlRow
          label="每日未读汇总"
          hint="约上午 9 点主动汇报 · 默认关"
        >
          <Toggle
            checked={digestOn}
            disabled={!enabled || !loaded}
            onCheckedChange={toggleDigest}
            srLabel="每日未读汇总"
          />
        </PolicyControlRow>

        <PolicyControlRow
          label="连通性"
          hint="主题与发件人仅当次可见，不进长期记忆。草稿不发送；发送走独立开关。"
        >
          {enabled && st?.supported ? (
            <Button
              variant="secondary"
              size="xs"
              loading={probing}
              onClick={() => void probe()}
            >
              {probing ? "读取中…" : "试读未读"}
            </Button>
          ) : (
            <span className="text-xs text-muted">打开总开关后可用</span>
          )}
        </PolicyControlRow>
      </div>

      <ConnectorStatus tone={tone}>{line}</ConnectorStatus>
    </section>
  );
}
