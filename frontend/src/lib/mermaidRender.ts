// mermaid 懒加载单例 + 串行渲染（plan-md-rich-render）。

type MermaidApi = {
  initialize: (opts: Record<string, unknown>) => void;
  render: (id: string, text: string) => Promise<{ svg: string }>;
};

let mermaidPromise: Promise<MermaidApi> | null = null;
let chain: Promise<unknown> = Promise.resolve();
let renderSeq = 0;

function readThemeVariables(): Record<string, string> {
  if (typeof window === "undefined") return {};
  const cs = getComputedStyle(document.documentElement);
  const pick = (name: string, fallback: string) =>
    cs.getPropertyValue(name).trim() || fallback;
  return {
    primaryColor: pick("--accent-wash", "#e8f2e0"),
    primaryTextColor: pick("--ink", "#1a1a1a"),
    primaryBorderColor: pick("--line", "#d0d0d0"),
    lineColor: pick("--line", "#d0d0d0"),
    secondaryColor: pick("--card", "#fff"),
    tertiaryColor: pick("--bg", "#f7f7f5"),
    background: pick("--card", "#fff"),
    mainBkg: pick("--card", "#fff"),
    nodeBorder: pick("--line", "#d0d0d0"),
    clusterBkg: pick("--bg-sunk", "#f0f0ee"),
    titleColor: pick("--ink", "#1a1a1a"),
    edgeLabelBackground: pick("--card", "#fff"),
    fontFamily: "inherit",
  };
}

async function loadMermaid(): Promise<MermaidApi> {
  if (!mermaidPromise) {
    mermaidPromise = import("mermaid").then((mod) => {
      const api = (mod.default ?? mod) as MermaidApi;
      api.initialize({
        startOnLoad: false,
        securityLevel: "strict",
        theme: "base",
        themeVariables: readThemeVariables(),
      });
      return api;
    });
  }
  return mermaidPromise;
}

/** 主题切换后清掉单例配置，下次 render 重新 initialize。 */
export function resetMermaidTheme(): void {
  mermaidPromise = null;
}

export async function renderMermaid(source: string): Promise<string> {
  const run = async () => {
    const api = await loadMermaid();
    // 每次带上当前主题变量（initialize 可重复调用）
    api.initialize({
      startOnLoad: false,
      securityLevel: "strict",
      theme: "base",
      themeVariables: readThemeVariables(),
    });
    renderSeq += 1;
    const id = `bonsai-mmd-${renderSeq}`;
    const { svg } = await api.render(id, source.trim());
    return svg;
  };
  const next = chain.then(run, run);
  chain = next.then(
    () => undefined,
    () => undefined
  );
  return next;
}
