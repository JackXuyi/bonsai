"use client";

// W3-T6：主动气泡「别烦我」→ 降频 3 天。
import { useState } from "react";
import { proactiveShutUp } from "@/lib/commands";

/** 与预测行芯片同形（原 .chip + .predict-row .chip）。 */
const predictChipClass =
  "chip min-h-touch cursor-pointer rounded-pill border border-solid border-line bg-card px-[11px] py-1 font-[inherit] font-normal text-[11.5px] leading-normal text-ink shadow-1 transition-[color,border-color,background,transform] duration-[0.16s] ease-[ease] hover:-translate-y-px hover:border-accent hover:bg-accent-wash hover:text-accent-ink focus-visible:border-accent focus-visible:outline-none focus-visible:shadow-focus disabled:transform-none disabled:cursor-default disabled:opacity-[0.45] motion-reduce:transition-none";

export function ProactiveShutUp({ onStick }: { onStick?: () => void }) {
  const [done, setDone] = useState(false);
  const [err, setErr] = useState<string | null>(null);

  async function shut() {
    try {
      await proactiveShutUp();
      setDone(true);
      setErr(null);
    } catch (e) {
      setErr(e instanceof Error ? e.message : String(e));
    }
    onStick?.();
  }

  if (done) {
    return (
      <>
        <br />
        <span className="badge">已记下。主动搭话先少三天。</span>
      </>
    );
  }

  return (
    <>
      <br />
      <div className="predict-row">
        <button
          type="button"
          className={predictChipClass}
          onClick={() => void shut()}
          data-testid="proactive-shut-up"
        >
          别烦我
        </button>
      </div>
      {err ? (
        <>
          <br />
          <span className="badge">没记下：{err}</span>
        </>
      ) : null}
    </>
  );
}
