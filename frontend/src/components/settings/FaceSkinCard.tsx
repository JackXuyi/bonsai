"use client";

// 设置页 · 形象卡（plan-face-custom-skins.md §6.2）：
// 1. 皮肤列表单选（内置 1 + 自定义 N）；
// 2. 选中自定义皮肤 → 7 槽位网格（上传/清除）+ 删除；
// 3. 新建皮肤输入行 + 说明文案（上限 + 隐私声明）。

import { useEffect, useState } from "react";
import { convertFileSrc } from "@tauri-apps/api/core";
import { Button } from "@/components/ui/Button";
import { CardHead } from "@/components/ui/CardHead";
import { Input } from "@/components/ui/Input";
import { InlineAlert } from "@/components/ui/InlineAlert";
import {
  BUILTIN_SKINS,
  DEFAULT_SKIN,
  SkinPreview,
  faceSkinById,
  type FaceSkin,
} from "@/components/face/skins";
import { SkinSlotGrid } from "./SkinSlotGrid";
import { ensureFaceSkinsLoaded, useFaceSkinStore } from "@/lib/stores/faceSkinStore";
import {
  faceSkinClearSlot,
  faceSkinCreate,
  faceSkinDelete,
  faceSkinPickAndImport,
} from "@/lib/commands";
import { useUiStore } from "@/lib/stores/uiStore";
import {
  skinManage,
  skinManageHead,
  skinManageTitle,
} from "@/components/face/faceClasses";
import { cn } from "@/lib/cn";
import { uiCard, hintLine } from "@/lib/uiText";

/** Rust 结构化错误 `face_<reason>: 中文说明` → 只取说明。 */
function errText(e: unknown): string {
  const raw = String(e);
  const idx = raw.indexOf(":");
  return idx > 0 ? raw.slice(idx + 1) : raw;
}

export function FaceSkinCard({
  embedded = false,
}: {
  embedded?: boolean;
} = {}) {
  const skinId = useFaceSkinStore((s) => s.skinId);
  const customSkins = useFaceSkinStore((s) => s.customSkins);
  const baseDir = useFaceSkinStore((s) => s.baseDir);
  const setSkin = useFaceSkinStore((s) => s.setSkin);
  const refreshCustomSkins = useFaceSkinStore((s) => s.refreshCustomSkins);
  const [newName, setNewName] = useState("");
  const [busy, setBusy] = useState(false);

  useEffect(() => {
    ensureFaceSkinsLoaded();
  }, []);

  const resolveCustom = (sid: string, file: string) =>
    baseDir ? convertFileSrc(`${baseDir}/face_skins/${sid}/${file}`) : undefined;

  // 选中 id 失效（皮肤被删 / persist 残留）→ 兜底内置默认
  const skin = faceSkinById(skinId, customSkins) ?? faceSkinById(DEFAULT_SKIN)!;
  const all: FaceSkin[] = [
    ...BUILTIN_SKINS,
    ...customSkins.map((m) => faceSkinById(m.id, customSkins)!),
  ];

  async function handleCreate() {
    if (!newName.trim() || busy) return;
    setBusy(true);
    try {
      const m = await faceSkinCreate(newName.trim());
      setNewName("");
      await refreshCustomSkins();
      setSkin(m.id);
      useUiStore.getState().pushToast(`已创建「${m.name}」，先上传一张平静表情`);
    } catch (e) {
      useUiStore.getState().pushToast(errText(e));
    } finally {
      setBusy(false);
    }
  }

  async function handleUpload(slot: string) {
    if (!skin.custom || busy) return;
    setBusy(true);
    try {
      await faceSkinPickAndImport(skin.id, slot);
      await refreshCustomSkins();
    } catch (e) {
      // 取消选择不弹错
      if (!String(e).includes("face_pick_cancelled")) {
        useUiStore.getState().pushToast(errText(e));
      }
    } finally {
      setBusy(false);
    }
  }

  async function handleClear(slot: string) {
    if (!skin.custom || busy) return;
    setBusy(true);
    try {
      await faceSkinClearSlot(skin.id, slot);
      await refreshCustomSkins();
    } catch (e) {
      useUiStore.getState().pushToast(errText(e));
    } finally {
      setBusy(false);
    }
  }

  async function handleDelete() {
    if (!skin.custom || busy) return;
    if (!window.confirm(`删除皮肤「${skin.name}」？图片会一并清掉。`)) return;
    setBusy(true);
    try {
      await faceSkinDelete(skin.id);
      await refreshCustomSkins();
      setSkin(DEFAULT_SKIN);
    } catch (e) {
      useUiStore.getState().pushToast(errText(e));
    } finally {
      setBusy(false);
    }
  }

  return (
    <div
      className={cn(uiCard, embedded && "settings-embed")}
      data-testid="face-skin-card"
    >
      <CardHead title="皮肤" sub="选一个顺眼的样子" />

      <div
        className="flex flex-wrap gap-2.5"
        role="radiogroup"
        aria-label="形象选择"
      >
        {all.map((s) => {
          const selected = s.id === skinId;
          return (
            <Button
              key={s.id}
              type="button"
              role="radio"
              aria-checked={selected}
              size="auto"
              variant="secondary"
              data-testid={`skin-${s.id}`}
              className={cn(
                "justify-start gap-2.5 text-left font-normal shadow-none",
                selected && "border-accent text-accent-ink bg-accent-wash"
              )}
              onClick={() => setSkin(s.id)}
            >
              <span
                className="inline-flex w-14 h-14 flex-none overflow-hidden rounded-[6px] border border-line bg-card box-border [&_img]:w-full [&_img]:h-full [&_img]:object-contain [&_img]:object-center"
                aria-hidden="true"
              >
                <SkinPreview skin={s} resolveCustom={resolveCustom} />
              </span>
              <span className="flex flex-col gap-0.5 items-start min-w-0">
                <span className="text-sm font-normal text-ink leading-tight">
                  {s.name}
                </span>
                <span className="text-xs text-muted leading-snug">{s.desc}</span>
              </span>
            </Button>
          );
        })}
      </div>

      {skin.kind === "custom" && (
        <div className={skinManage} data-testid="skin-manage">
          <div className={skinManageHead}>
            <span className={skinManageTitle}>「{skin.name}」的表情图</span>
            <Button
              variant="danger"
              size="sm"
              data-testid="skin-delete"
              onClick={() => void handleDelete()}
            >
              删除此皮肤
            </Button>
          </div>
          <SkinSlotGrid
            skinId={skin.id}
            slots={skin.manifest.slots}
            resolveSrc={resolveCustom}
            onUpload={(slot) => void handleUpload(slot)}
            onClear={(slot) => void handleClear(slot)}
          />
          <p className={hintLine}>
            「平静」图必传，其它表情缺了会用它顶上。图片请用正方形，边长{" "}
            <b>256–1024px</b>（推荐 512），PNG / JPEG / WebP，单张不超过 2MB。
          </p>
        </div>
      )}

      <div className="flex gap-2 mt-3.5 items-center" data-testid="skin-create">
        <Input
          size="md"
          className="flex-1 max-w-[240px] min-w-0"
          data-testid="skin-create-input"
          placeholder="给新样子起个名（如：我的猫）"
          maxLength={20}
          value={newName}
          onChange={(e) => setNewName(e.target.value)}
          onKeyDown={(e) => e.key === "Enter" && void handleCreate()}
        />
        <Button
          variant="secondary"
          size="md"
          data-testid="skin-create-btn"
          loading={busy}
          disabled={busy || !newName.trim()}
          onClick={() => void handleCreate()}
        >
          新建皮肤
        </Button>
      </div>

      <InlineAlert tone="status" className="mt-2.5">
        正在用：{skin.name}。图片只留在本机，最多 10 套；会完整显示原图，不会裁切。
      </InlineAlert>
    </div>
  );
}
