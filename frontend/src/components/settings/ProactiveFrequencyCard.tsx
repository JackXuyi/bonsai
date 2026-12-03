"use client";

// W3-T5：主动频率 low/default/high → 日配额 0/1/2（非「亲密度」）。
import { useCallback, useEffect, useState } from "react";
import {
  proactiveFrequencyGet,
  proactiveFrequencySet,
} from "@/lib/commands";
import { inTauri } from "@/lib/tauriInvoke";
import { toast } from "@/lib/stores/uiStore";

export type ProactiveFrequency = "low" | "default" | "high";

const OPTIONS: { value: ProactiveFrequency; label: string; hint: string }[] = [
  { value: "low", label: "少", hint: "本日不主动开口" },
  { value: "default", label: "默认", hint: "每天大约一条" },
  { value: "high", label: "多", hint: "每天最多两条" },
];

export function ProactiveFrequencyCard({
  embedded = false,
}: {
  embedded?: boolean;
} = {}) {
  const [value, setValue] = useState<ProactiveFrequency>("default");
  const [loading, setLoading] = useState(true);

  const refresh = useCallback(async () => {
    if (!inTauri) {
      setLoading(false);
      return;
    }
    try {
      const v = await proactiveFrequencyGet();
      if (v === "low" || v === "default" || v === "high") setValue(v);
    } catch {
      toast("主动频率读不到");
    } finally {
      setLoading(false);
    }
  }, []);

  useEffect(() => {
    void refresh();
  }, [refresh]);

  async function pick(next: ProactiveFrequency) {
    const prev = value;
    setValue(next);
    if (!inTauri) return;
    try {
      await proactiveFrequencySet(next);
      toast(`主动频率已设为「${OPTIONS.find((o) => o.value === next)?.label}」`);
    } catch {
      setValue(prev);
      toast("频率没存上");
    }
  }

  return (
    <section
      className={`card${embedded ? " settings-embed" : ""}`}
      data-testid="proactive-frequency-card"
    >
      {embedded ? null : (
        <div className="card-head">
          <div className="card-titles">
            <span className="card-title">主动频率</span>
            <span className="card-sub">它多久会先开口 · 可随时拧</span>
          </div>
        </div>
      )}
      <p className="hint-line">
        管的是打扰配额，不是亲密度。气泡上点「别烦我」会再降三天。
      </p>
      {loading ? (
        <p className="hint-line">读取中…</p>
      ) : (
        <div className="predict-row" role="radiogroup" aria-label="主动频率">
          {OPTIONS.map((o) => (
            <button
              key={o.value}
              type="button"
              className={`chip${value === o.value ? " on" : ""}`}
              aria-checked={value === o.value}
              aria-pressed={value === o.value}
              role="radio"
              title={o.hint}
              onClick={() => void pick(o.value)}
              data-testid={`proactive-freq-${o.value}`}
            >
              {o.label}
            </button>
          ))}
        </div>
      )}
    </section>
  );
}
