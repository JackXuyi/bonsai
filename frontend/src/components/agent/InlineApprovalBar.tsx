"use client";

// 聊天内授权条（plan-chat-agent-inline）：替代全屏 ApprovalCard。
// 事件仍是 tool:approval_required；回执 mcp_approval_reply；等待 60s。
// plan_confirm → PlanConfirmCard（plan-task-delivery M3）。
import { useEffect, useRef, useState } from "react";
import {
  mcpApprovalReply,
  sessionSetRunMode,
  type ApprovalReplyScope,
} from "@/lib/commands";
import { parsePlanConfirmSummary } from "@/lib/planConfirm";
import { showSessionAllow } from "@/lib/sessionPolicy";
import { useSessionStore } from "@/lib/stores/sessionStore";
import { useUiStore } from "@/lib/stores/uiStore";
import { useTauriEvent } from "@/lib/tauriListen";
import { inTauri } from "@/lib/tauriInvoke";
import { ToolArgsView } from "@/components/agent/ToolArgsView";
import { PlanConfirmCard } from "@/components/agent/PlanConfirmCard";
import {
  settingsBtn,
  settingsBtnGhost,
} from "@/components/settings/settingsClasses";
import { cn } from "@/lib/cn";
import {
  inlineApproval,
  inlineApprovalActions,
  inlineApprovalArgs,
  inlineApprovalSub,
  inlineApprovalTitle,
  inlineApprovalToast,
} from "@/components/chat/composerClasses";

/** 与 Rust `APPROVAL_WAIT` 对齐（秒）。 */
export const APPROVAL_WAIT_SECS = 60;

interface ApprovalRequest {
  id: number;
  tool: string;
  source: string;
  remote: boolean;
  argsSummary: string;
}

export type InlineApprovalPlacement = "dock" | "toast";

export interface InlineApprovalBarProps {
  /** dock = composer 上方；toast = 非聊天页底部非模态条 */
  placement?: InlineApprovalPlacement;
  /** 有待批请求时通知（Composer 用来藏 ChatPet，避免遮挡授权钮） */
  onActiveChange?: (active: boolean) => void;
}

/**
 * 单槽待批：后端同一时刻只有一个请求。Esc = 拒绝（Q1）。
 */
export function InlineApprovalBar({
  placement = "dock",
  onActiveChange,
}: InlineApprovalBarProps) {
  const [req, setReq] = useState<ApprovalRequest | null>(null);
  const [stale, setStale] = useState(false);
  const [busy, setBusy] = useState(false);
  const [leftSecs, setLeftSecs] = useState(APPROVAL_WAIT_SECS);
  const allowRef = useRef<HTMLButtonElement>(null);
  const startedAt = useRef<number>(0);

  useTauriEvent<ApprovalRequest>("tool:approval_required", (payload) => {
    setStale(false);
    setBusy(false);
    setReq(payload);
    startedAt.current = Date.now();
    setLeftSecs(APPROVAL_WAIT_SECS);
  });

  useEffect(() => {
    onActiveChange?.(req != null);
    return () => onActiveChange?.(false);
  }, [req, onActiveChange]);

  useEffect(() => {
    if (!req || stale) return;
    const tick = () => {
      const left = Math.max(
        0,
        APPROVAL_WAIT_SECS - Math.floor((Date.now() - startedAt.current) / 1000),
      );
      setLeftSecs(left);
      if (left === 0) setStale(true);
    };
    tick();
    const id = window.setInterval(tick, 250);
    return () => window.clearInterval(id);
  }, [req, stale]);

  useEffect(() => {
    if (!req || stale || req.tool === "plan_confirm") return;
    allowRef.current?.focus();
  }, [req, stale]);

  useEffect(() => {
    if (!req || stale) return;
    function onKey(e: KeyboardEvent) {
      if (e.key === "Escape") {
        e.preventDefault();
        void reply(false);
      }
    }
    window.addEventListener("keydown", onKey);
    return () => window.removeEventListener("keydown", onKey);
    // reply closes over req; rebind when req changes
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, [req, stale, busy]);

  if (!req) return null;

  async function reply(allow: boolean, scope: ApprovalReplyScope = "once") {
    const r = req;
    if (!r || busy) return;
    setBusy(true);
    try {
      const accepted = await mcpApprovalReply(r.id, allow, allow ? scope : "once");
      if (accepted) {
        setReq(null);
        setStale(false);
      } else {
        setStale(true);
      }
    } catch {
      setStale(true);
    } finally {
      setBusy(false);
    }
  }

  async function onPlanExecute() {
    const r = req;
    if (!r || busy) return;
    setBusy(true);
    try {
      // 先切 Do（UI 同步）；后端 confirm 通过后也会 promote 本轮 kit。
      if (inTauri) {
        const sid = useSessionStore.getState().currentId;
        try {
          await sessionSetRunMode(sid, "do");
          await useSessionStore.getState().load();
        } catch {
          // 模式切换失败不阻断确认——后端仍会 promote 本轮
        }
      }
      const accepted = await mcpApprovalReply(r.id, true, "once");
      if (accepted) {
        setReq(null);
        setStale(false);
      } else {
        setStale(true);
      }
    } catch {
      setStale(true);
    } finally {
      setBusy(false);
    }
  }

  async function onPlanRevise() {
    const r = req;
    if (!r || busy) return;
    const preview = parsePlanConfirmSummary(r.argsSummary);
    setBusy(true);
    try {
      const accepted = await mcpApprovalReply(r.id, false, "once");
      if (accepted) {
        setReq(null);
        setStale(false);
        useUiStore
          .getState()
          .setComposerPrefill(
            `先改一下计划「${preview.goal}」：`,
          );
      } else {
        setStale(true);
      }
    } catch {
      setStale(true);
    } finally {
      setBusy(false);
    }
  }

  const rootClass = cn(
    inlineApproval,
    placement === "toast" && inlineApprovalToast
  );

  if (req.tool === "plan_confirm") {
    return (
      <div
        className={rootClass}
        role="region"
        aria-label="计划确认"
        data-testid="approval-card"
        data-placement={placement}
        data-kind="plan_confirm"
      >
        <PlanConfirmCard
          argsSummary={req.argsSummary}
          leftSecs={leftSecs}
          busy={busy}
          stale={stale}
          onExecute={() => void onPlanExecute()}
          onRevise={() => void onPlanRevise()}
          onCancel={() => void reply(false)}
          onDismissStale={() => {
            setReq(null);
            setStale(false);
          }}
        />
      </div>
    );
  }

  return (
    <div
      className={rootClass}
      role="region"
      aria-label="工具调用授权"
      data-testid="approval-card"
      data-placement={placement}
    >
      <p className={inlineApprovalTitle}>
        {`允许调用工具「${req.tool}」？`}
      </p>
      <p className={inlineApprovalSub}>
        来源：{req.source}
        {req.remote ? "（远程服务，参数会出设备）" : "（本机）"}
      </p>
      <ToolArgsView raw={req.argsSummary} className={inlineApprovalArgs} />
      {stale ? (
        <>
          <p className={inlineApprovalSub}>
            这次请求已经过期（1 分钟未回应即视为拒绝）。
          </p>
          <div className={inlineApprovalActions}>
            <button
              type="button"
              className={settingsBtnGhost}
              onClick={() => {
                setReq(null);
                setStale(false);
              }}
            >
              知道了
            </button>
          </div>
        </>
      ) : (
        <>
          <p className={inlineApprovalSub} data-testid="approval-countdown">
            {leftSecs} 秒内不回应视为拒绝。
          </p>
          <div className={inlineApprovalActions}>
            <button
              type="button"
              className={settingsBtnGhost}
              disabled={busy}
              onClick={() => void reply(false)}
            >
              拒绝
            </button>
            {showSessionAllow(req.tool) ? (
              <button
                type="button"
                className={settingsBtnGhost}
                disabled={busy}
                title="本会话内再次调用同一工具不再询问"
                onClick={() => void reply(true, "session")}
              >
                本会话允许
              </button>
            ) : null}
            <button
              type="button"
              className={settingsBtn}
              ref={allowRef}
              disabled={busy}
              onClick={() => void reply(true, "once")}
            >
              允许本次
            </button>
          </div>
        </>
      )}
    </div>
  );
}
