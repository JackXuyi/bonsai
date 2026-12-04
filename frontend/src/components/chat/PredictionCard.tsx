"use client";

// 预测-验证卡（旧 addPrediction 的三个 verdict 按钮；反馈直达记忆层）。
// W2-T6：文案对齐 persona 短称呼；hit/miss/shut_up 键不变。
import { useEffect, useState } from "react";
import { predictionFeedback } from "@/lib/commands";
import { usePersonaStore } from "@/lib/stores/personaStore";

/** 预测行芯片：底同空态 .chip，尺寸是 bubble.css .predict-row .chip 的最终值。 */
const predictChipClass =
  "chip min-h-touch cursor-pointer rounded-pill border border-solid border-line bg-card px-[11px] py-1 font-[inherit] font-normal text-[11.5px] leading-normal text-ink shadow-1 transition-[color,border-color,background,transform] duration-[0.16s] ease-[ease] hover:-translate-y-px hover:border-accent hover:bg-accent-wash hover:text-accent-ink focus-visible:border-accent focus-visible:outline-none focus-visible:shadow-focus disabled:transform-none disabled:cursor-default disabled:opacity-[0.45] motion-reduce:transition-none";

const VERDICTS = [
  { key: "hit", label: "猜对了" },
  { key: "miss", label: "猜错了" },
  { key: "shut_up", label: "别烦我" },
];

function verdictNotes(name: string): Record<string, string> {
  return {
    hit: `已记下：猜对了。${name}会把这条学得更牢。`,
    miss: `已记下：猜错了。${name}会降低这类猜测。`,
    shut_up: "已记下。这类猜测先停 3 天。",
  };
}

export function PredictionCard({ id, onStick }: { id: number; onStick?: () => void }) {
  const name = usePersonaStore((s) => s.name);
  const ensure = usePersonaStore((s) => s.ensureLoaded);
  const [badge, setBadge] = useState(`${name}猜的 · 预测验证`);
  const [disabled, setDisabled] = useState(false);

  useEffect(() => {
    ensure();
  }, [ensure]);

  useEffect(() => {
    if (!disabled) setBadge(`${name}猜的 · 预测验证`);
  }, [name, disabled]);

  async function vote(key: string) {
    setDisabled(true);
    const notes = verdictNotes(name);
    try {
      const applied = await predictionFeedback(id, key);
      setBadge(
        applied ? notes[key] : "这条已经过了反馈窗口（48 小时），没有记。"
      );
    } catch (err) {
      setBadge(`反馈失败：${err}`);
      setDisabled(false);
    }
    onStick?.();
  }

  return (
    <>
      <br />
      <span className="badge">{badge}</span>
      <div className="predict-row">
        {VERDICTS.map((v) => (
          <button
            key={v.key}
            className={predictChipClass}
            disabled={disabled}
            onClick={() => vote(v.key)}
          >
            {v.label}
          </button>
        ))}
      </div>
    </>
  );
}
