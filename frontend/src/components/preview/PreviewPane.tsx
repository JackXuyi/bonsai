"use client";

// 表情预览按钮区：瞬态表情演示（face_preview）；不暴露成长形态切换。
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

export function PreviewPane() {
  const faceState = useUiStore((s) => s.faceState);
  const setFaceState = useUiStore((s) => s.setFaceState);

  function pickState(s: string) {
    setFaceState(s);
    if (inTauri) facePreview(s).catch(() => {});
  }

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
      <p className={`${hintLine} mt-auto pb-1.5 text-center`}>
        点一下切换表情预览，不会真的改它。
      </p>
    </>
  );
}
