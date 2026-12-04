"use client";

// 表情页按钮区（旧 tab-preview）：瞬态表情 + 形态演示 + 提示。
// 都只是看看：表情走 face_preview（Rust 状态机会推回真实态），
// 形态演示只覆盖本地渲染（stagePreview），不碰真实成长状态。
// 大脸由 /face 页渲染，本组件只出按钮排。
import { Button } from "@/components/ui/Button";
import { facePreview } from "@/lib/commands";
import { inTauri } from "@/lib/tauriInvoke";
import { useUiStore } from "@/lib/stores/uiStore";
import { FACE_STATES } from "@/lib/types";
import { hintLine } from "@/lib/uiText";

const STATE_LABELS: Record<string, string> = {
  calm: "平静",
  focused: "专注",
  sleepy: "困",
  greeted: "被搭话",
  displeased: "不高兴",
  thinking: "思考",
  proud: "得意",
};

const STAGE_LABELS = ["破土", "抽枝", "成形", "成景"];

export function PreviewPane() {
  const faceState = useUiStore((s) => s.faceState);
  const setFaceState = useUiStore((s) => s.setFaceState);
  const growth = useUiStore((s) => s.growth);
  const stagePreview = useUiStore((s) => s.stagePreview);
  const setStagePreview = useUiStore((s) => s.setStagePreview);

  function pickState(s: string) {
    setFaceState(s);
    if (inTauri) facePreview(s).catch(() => {});
  }

  function pickStage(stage: number) {
    setStagePreview({
      stage,
      dormant: growth?.dormant ?? false,
    });
  }

  function pickDormant() {
    setStagePreview({
      stage: growth?.stage ?? 0,
      dormant: true,
    });
  }

  const activeStage = stagePreview?.stage ?? growth?.stage ?? 0;
  const activeDormant = stagePreview?.dormant ?? growth?.dormant ?? false;

  const stageBtnActive = (i: number) => !activeDormant && activeStage === i;
  const dormantBtnActive = () => activeDormant;

  return (
    <>
      <div className="flex flex-wrap justify-center gap-1.5 pt-0.5">
        {FACE_STATES.map((s) => (
          <Button
            key={s}
            type="button"
            size="sm"
            variant={faceState === s ? "primary" : "secondary"}
            onClick={() => pickState(s)}
          >
            {STATE_LABELS[s]}
          </Button>
        ))}
      </div>
      <div className="flex flex-wrap justify-center gap-1.5 mt-1.5">
        {STAGE_LABELS.map((label, i) => (
          <Button
            key={label}
            type="button"
            size="sm"
            variant={stageBtnActive(i) ? "primary" : "secondary"}
            onClick={() => pickStage(i)}
          >
            {label}
          </Button>
        ))}
        <Button
          type="button"
          size="sm"
          variant={dormantBtnActive() ? "primary" : "secondary"}
          onClick={pickDormant}
        >
          休眠
        </Button>
      </div>
      <p className={`${hintLine} mt-auto pb-1.5 text-center`}>
        点脸就是打招呼。上面切换表情、下面看看成长模样，
        <br />
        都只是预览，不会真的改它。
      </p>
    </>
  );
}
