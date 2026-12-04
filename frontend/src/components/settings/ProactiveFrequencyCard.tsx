"use client";

// W3-T5：主动频率 low/default/high → 日配额 0/1/2（非「亲密度」）。
import { useCallback, useEffect, useState } from "react";
import { Button } from "@/components/ui/Button";
import { CardHead } from "@/components/ui/CardHead";
import { InlineAlert } from "@/components/ui/InlineAlert";
import {
  proactiveFrequencyGet,
  proactiveFrequencySet,
} from "@/lib/commands";
import { inTauri } from "@/lib/tauriInvoke";
import { toast } from "@/lib/stores/uiStore";
import { hintLine } from "@/lib/uiText";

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
  const [loadError, setLoadError] = useState(false);

  const refresh = useCallback(async () => {
    if (!inTauri) {
      setLoading(false);
      setLoadError(false);
      return;
    }
    setLoading(true);
    setLoadError(false);
    try {
      const v = await proactiveFrequencyGet();
      if (v === "low" || v === "default" || v === "high") setValue(v);
    } catch {
      setLoadError(true);
      toast("主动频率读不到");
    } finally {
      setLoading(false);
    }
  }, []);

  useEffect(() => {
    void refresh();
  }, [refresh]);

  async function pick(next: ProactiveFrequency) {
    if (loading) return;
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
      aria-busy={loading || undefined}
    >
      {embedded ? null : (
        <CardHead title="主动频率" sub="它多久会先开口 · 可随时拧" />
      )}
      <p className={hintLine}>
        决定它会不会主动来找你。气泡上点「别烦我」，三天内都会安静一点。
      </p>

      {loadError ? (
        <InlineAlert className="mt-2">
          读不到当前频率。
          <Button
            variant="ghost"
            size="sm"
            className="ml-2 align-baseline"
            onClick={() => void refresh()}
          >
            重试
          </Button>
        </InlineAlert>
      ) : null}
      <div
        className="flex flex-wrap gap-2 mt-2"
        role="radiogroup"
        aria-label="主动频率"
        aria-disabled={loading || undefined}
      >
        {OPTIONS.map((o) => (
          <Button
            key={o.value}
            variant={value === o.value ? "secondary" : "ghost"}
            size="sm"
            aria-checked={value === o.value}
            role="radio"
            title={o.hint}
            disabled={loading}
            onClick={() => void pick(o.value)}
            data-testid={`proactive-freq-${o.value}`}
            className={value === o.value ? "border-accent" : undefined}
          >
            {o.label}
          </Button>
        ))}
      </div>
      {loading ? (
        <p className={hintLine} role="status">
          读取中…
        </p>
      ) : null}
    </section>
  );
}
