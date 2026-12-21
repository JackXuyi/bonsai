"use client";

import { create } from "zustand";
import {
  FACE_STATES,
  type AbilityStatus,
  type FaceState,
  type GrowthStatus,
  type RelationshipStatus,
} from "@/lib/types";

export interface Toast {
  id: number;
  text: string;
}

export interface ToolResult {
  title: string;
  text?: string;
  pairs?: [string, string][];
}

/** 未确认云端 opt-in 时挂起的动作；确认后由 CloudOptinHost 执行。 */
export type CloudOptinIntent =
  | { type: "activate"; entryId: string }
  | { type: "switch_do"; sessionId: string };

const TOAST_CAP = 4;
const TOAST_VISIBLE_MS = 1900;

interface UiState {
  faceState: FaceState;
  growth: GrowthStatus | null;
  relationship: RelationshipStatus | null;
  ability: AbilityStatus | null;
  /** 表情页形态演示的临时覆盖（null = 用真实 growth） */
  stagePreview: { stage: number; dormant: boolean } | null;
  /** 云端 opt-in 警示每会话只弹一次（spec-m2 §3） */
  cloudOptinAcked: boolean;
  /** 未确认时挂起的切云端动作；null = 无弹窗 */
  cloudOptinIntent: CloudOptinIntent | null;
  toolResult: ToolResult | null;
  /** window:shown 断点计数（托盘唤起 / growth 播报重引导的触发器） */
  windowShownAt: number;
  /** Companion：左会话抽屉开关（⌘⇧O / ChatChrome ≡） */
  sessionDrawerOpen: boolean;
  /** 右侧产物面板；不持久化。 */
  artifactPanelOpen: boolean;
  /** 产物条「再改一版」等预填 Composer；消费后清空 */
  composerPrefill: string | null;
  /** 右侧产物预览的路径；null = 关闭。不持久化。 */
  artifactPreviewPath: string | null;
  /** 同一路径再次打开或写成功时递增，驱动预览重读。 */
  artifactPreviewReload: number;
  /** persona-3d L2：递增触发舞台 reset 微演（重新认识） */
  model3dOneShotAt: number;
  toasts: Toast[];
  setFaceState: (s: string) => void;
  setGrowth: (g: GrowthStatus | null) => void;
  setRelationship: (r: RelationshipStatus | null) => void;
  setAbility: (a: AbilityStatus | null) => void;
  setStagePreview: (p: { stage: number; dormant: boolean } | null) => void;
  ackCloudOptin: () => void;
  openCloudOptin: (intent: CloudOptinIntent) => void;
  clearCloudOptin: () => void;
  setToolResult: (r: ToolResult | null) => void;
  bumpWindowShown: () => void;
  setSessionDrawerOpen: (open: boolean) => void;
  toggleSessionDrawer: () => void;
  setArtifactPanelOpen: (open: boolean) => void;
  setComposerPrefill: (text: string | null) => void;
  setArtifactPreviewPath: (path: string | null) => void;
  /** 仅当当前预览就是该路径时递增 reload。 */
  bumpArtifactPreview: (path: string) => void;
  pulseModel3DReset: () => void;
  pushToast: (text: string) => void;
  dismissToast: (id: number) => void;
}

let toastSeq = 0;
let toastTimer: ReturnType<typeof setTimeout> | undefined;

export const useUiStore = create<UiState>((set) => ({
  faceState: "calm",
  growth: null,
  relationship: null,
  ability: null,
  stagePreview: null,
  cloudOptinAcked: false,
  cloudOptinIntent: null,
  toolResult: null,
  windowShownAt: 0,
  sessionDrawerOpen: false,
  artifactPanelOpen: false,
  composerPrefill: null,
  artifactPreviewPath: null,
  artifactPreviewReload: 0,
  model3dOneShotAt: 0,
  toasts: [],
  setFaceState: (s) => {
    if (!FACE_STATES.includes(s as FaceState)) return;
    set({ faceState: s as FaceState });
  },
  setGrowth: (g) => set({ growth: g, stagePreview: null }),
  setRelationship: (r) => set({ relationship: r }),
  setAbility: (a) => set({ ability: a }),
  setStagePreview: (p) => set({ stagePreview: p }),
  ackCloudOptin: () => set({ cloudOptinAcked: true }),
  openCloudOptin: (intent) => set({ cloudOptinIntent: intent }),
  clearCloudOptin: () => set({ cloudOptinIntent: null }),
  setToolResult: (r) => set({ toolResult: r }),
  bumpWindowShown: () => set((st) => ({ windowShownAt: st.windowShownAt + 1 })),
  setSessionDrawerOpen: (open) => set({ sessionDrawerOpen: open }),
  toggleSessionDrawer: () =>
    set((st) => ({ sessionDrawerOpen: !st.sessionDrawerOpen })),
  setArtifactPanelOpen: (open) => set({ artifactPanelOpen: open }),
  setComposerPrefill: (text) => set({ composerPrefill: text }),
  setArtifactPreviewPath: (path) =>
    set((st) => {
      if (path === null) {
        return st.artifactPreviewPath === null ? st : { artifactPreviewPath: null };
      }
      if (path === st.artifactPreviewPath) {
        return { artifactPreviewReload: st.artifactPreviewReload + 1 };
      }
      return {
        artifactPreviewPath: path,
        artifactPreviewReload: st.artifactPreviewReload + 1,
      };
    }),
  bumpArtifactPreview: (path) =>
    set((st) =>
      st.artifactPreviewPath === path
        ? { artifactPreviewReload: st.artifactPreviewReload + 1 }
        : st
    ),
  pulseModel3DReset: () =>
    set((st) => ({ model3dOneShotAt: st.model3dOneShotAt + 1 })),
  pushToast: (text) => {
    const id = ++toastSeq;
    set((st) => ({ toasts: [...st.toasts, { id, text }].slice(-TOAST_CAP) }));
    clearTimeout(toastTimer);
    toastTimer = setTimeout(
      () => set((st) => ({ toasts: st.toasts.filter((t) => t.id !== id) })),
      TOAST_VISIBLE_MS
    );
  },
  dismissToast: (id) =>
    set((st) => ({ toasts: st.toasts.filter((t) => t.id !== id) })),
}));

/** 模块级 toast（等价旧 main.js 的全局 toast()）。 */
export function toast(text: string) {
  useUiStore.getState().pushToast(text);
}
