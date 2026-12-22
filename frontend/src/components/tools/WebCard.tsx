"use client";

// Web 检索卡（P3-3 + plan-web-deepseek-search/v1）：总开关 + 搜索后端；
// DeepSeek 用独立 API Key，与云端模型配置无关。默认关——搜索词会外发。
import { useCallback, useEffect, useState } from "react";
import { PolicyControlRow } from "@/components/agent/PolicyControlRow";
import {
  ConnectorOffHint,
  ConnectorStatus,
  type ConnectorStatusTone,
} from "@/components/tools/ConnectorStatus";
import { Button } from "@/components/ui/Button";
import { IconButton } from "@/components/ui/IconButton";
import { CardHead } from "@/components/ui/CardHead";
import { Input } from "@/components/ui/Input";
import { Segmented } from "@/components/ui/Segmented";
import { Toggle } from "@/components/ui/Toggle";
import { webSetConfig, webStatus } from "@/lib/commands";
import { inTauri } from "@/lib/tauriInvoke";
import { toast, useUiStore } from "@/lib/stores/uiStore";
import type { WebSearchProvider, WebStatus } from "@/lib/types";
import { cn } from "@/lib/cn";
import { uiCard } from "@/lib/uiText";

const PROVIDER_OPTS: { value: WebSearchProvider; label: string; testId: string }[] = [
  { value: "duckduckgo", label: "DuckDuckGo", testId: "web-provider-ddg" },
  { value: "deepseek", label: "DeepSeek", testId: "web-provider-deepseek" },
];

export function WebCard({ active }: { active: boolean }) {
  const [st, setSt] = useState<WebStatus | null>(null);
  const [line, setLine] = useState("Web 检索未开启");
  const [tone, setTone] = useState<ConnectorStatusTone>("muted");
  const [loaded, setLoaded] = useState(false);
  const [keyDraft, setKeyDraft] = useState("");
  const [baseDraft, setBaseDraft] = useState("");
  const [showAdvanced, setShowAdvanced] = useState(false);
  const windowShownAt = useUiStore((s) => s.windowShownAt);

  const refresh = useCallback(async () => {
    if (!inTauri) {
      setLine("浏览器预览模式：后端未连接");
      setTone("muted");
      setLoaded(true);
      return;
    }
    try {
      const next = await webStatus();
      setSt(next);
      setBaseDraft(next.deepseek_base_url);
      setKeyDraft("");
    } catch {
      setLine("Web 检索状态读取失败");
      setTone("danger");
    } finally {
      setLoaded(true);
    }
  }, []);

  useEffect(() => {
    if (!st) return;
    if (!st.enabled) {
      setLine("Web 检索未开启（默认关闭）");
      setTone("muted");
      return;
    }
    if (st.search_provider === "deepseek" && !st.has_deepseek_api_key) {
      setLine("DeepSeek Search 未配置 API Key");
      setTone("danger");
      return;
    }
    const backend =
      st.search_provider === "deepseek" ? "DeepSeek Search" : "DuckDuckGo";
    setLine(`已开启 · ${backend} · 可搜索网页并总结`);
    setTone("ok");
  }, [st]);

  useEffect(() => {
    if (active) void refresh();
  }, [active, refresh, windowShownAt]);

  async function patch(opts: Parameters<typeof webSetConfig>[0]) {
    if (!inTauri) return;
    try {
      const next = await webSetConfig(opts);
      setSt(next);
      setBaseDraft(next.deepseek_base_url);
      if (opts.deepseek_api_key !== undefined) setKeyDraft("");
    } catch (e) {
      const msg = e instanceof Error ? e.message : String(e);
      toast(msg.includes(":") ? msg.split(":").slice(1).join(":") : "Web 检索设置失败");
    }
  }

  const enabled = !!st?.enabled;
  const provider: WebSearchProvider = st?.search_provider ?? "duckduckgo";
  const isDeepseek = provider === "deepseek";

  return (
    <section className={uiCard} data-testid="web-card">
      <CardHead
        title="Web 检索"
        sub="搜索网页 · 读取正文 · 总结引用"
        action={
          <Toggle
            variant="master"
            title="总开关"
            label="总开关"
            srLabel="开启 Web 检索"
            checked={enabled}
            disabled={!loaded && inTauri}
            onCheckedChange={(on) => void patch({ enabled: on })}
          />
        }
      />

      {!enabled ? (
        <ConnectorOffHint>
          打开后搜索词会发往所选搜索后端，网页内容会发往已配置的云端模型。
        </ConnectorOffHint>
      ) : null}

      <div
        className={cn(
          "flex flex-col gap-3",
          !enabled && "pointer-events-none opacity-40"
        )}
      >
        <PolicyControlRow
          label="搜索后端"
          hint={
            isDeepseek
              ? "搜索词会发送给 DeepSeek 搜索服务；网页内容会发送给已配置的云端模型用于总结。断网或失败会明说，不会编造搜索结果；内容不进记忆。"
              : "搜索词会发送给 DuckDuckGo；网页内容会发送给已配置的云端模型（如 DeepSeek）用于总结。断网或失败会明说，不会编造搜索结果；内容不进记忆。"
          }
        >
          <Segmented
            aria-label="搜索后端"
            size="sm"
            value={provider}
            disabled={!enabled}
            onChange={(v) => void patch({ search_provider: v })}
            options={PROVIDER_OPTS}
          />
        </PolicyControlRow>

        {isDeepseek ? (
          <div className="flex flex-col gap-3" data-testid="web-deepseek-fields">
            <PolicyControlRow
              label="DeepSeek Search API Key"
              hint="此 Key 仅用于网页搜索，与「云端模型」里的 DeepSeek 配置无关。"
            >
              <div className="flex w-full max-w-md flex-wrap items-center justify-end gap-2">
                <Input
                  type="password"
                  size="sm"
                  className="!w-[min(100%,12rem)]"
                  autoComplete="off"
                  placeholder={
                    st?.has_deepseek_api_key
                      ? "已保存 · 留空表示不改"
                      : "sk-…"
                  }
                  value={keyDraft}
                  onChange={(e) => setKeyDraft(e.target.value)}
                />
                <Button
                  type="button"
                  size="xs"
                  variant="secondary"
                  disabled={!keyDraft.trim()}
                  onClick={() =>
                    void patch({ deepseek_api_key: keyDraft.trim() })
                  }
                >
                  保存
                </Button>
                {st?.has_deepseek_api_key ? (
                  <IconButton
                    label="清除 API Key"
                    icon="eraser"
                    size="xs"
                    onClick={() => void patch({ deepseek_api_key: "" })}
                  />
                ) : null}
              </div>
            </PolicyControlRow>
            <button
              type="button"
              className="self-start text-xs text-muted underline-offset-2 hover:underline min-[560px]:self-end"
              onClick={() => setShowAdvanced((v) => !v)}
            >
              {showAdvanced ? "收起高级" : "高级：接口地址"}
            </button>
            {showAdvanced ? (
              <PolicyControlRow label="接口地址（主机根，不要带 /v1）">
                <div className="flex w-full max-w-md flex-wrap items-center justify-end gap-2">
                  <Input
                    size="sm"
                    className="!w-[min(100%,12rem)]"
                    value={baseDraft}
                    onChange={(e) => setBaseDraft(e.target.value)}
                  />
                  <Button
                    type="button"
                    size="xs"
                    variant="secondary"
                    onClick={() =>
                      void patch({ deepseek_base_url: baseDraft.trim() })
                    }
                  >
                    保存地址
                  </Button>
                </div>
              </PolicyControlRow>
            ) : null}
          </div>
        ) : null}
      </div>

      <ConnectorStatus tone={tone}>{line}</ConnectorStatus>
    </section>
  );
}
