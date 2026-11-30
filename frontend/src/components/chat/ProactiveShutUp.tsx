"use client";

// W3-T6：主动气泡「别烦我」→ 降频 3 天。
import { useState } from "react";
import { proactiveShutUp } from "@/lib/commands";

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
          className="chip"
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
