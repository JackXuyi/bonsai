// markmap 懒加载；Transformer 不挂 CDN 插件（plan-md-rich-render）。

type INode = {
  content: string;
  children?: INode[];
  payload?: { fold?: number };
};

type TransformerLike = {
  transform: (md: string) => { root: INode };
};

type MarkmapLike = {
  fit: () => void;
  destroy?: () => void;
  setData: (data: INode) => void;
};

let transformerPromise: Promise<TransformerLike> | null = null;

/** 暴露给单测：插件列表必须为空（禁 CDN）。 */
export const MARKMAP_TRANSFORMER_PLUGINS: unknown[] = [];

async function loadTransformer(): Promise<TransformerLike> {
  if (!transformerPromise) {
    transformerPromise = import("markmap-lib").then((mod) => {
      const Transformer = mod.Transformer as new (
        plugins?: unknown[]
      ) => TransformerLike;
      return new Transformer(MARKMAP_TRANSFORMER_PLUGINS);
    });
  }
  return transformerPromise;
}

export async function transformMarkmap(source: string): Promise<INode> {
  const t = await loadTransformer();
  return t.transform(source.trim()).root;
}

export async function mountMarkmap(
  svg: SVGSVGElement,
  root: INode,
  opts: { zoom?: boolean }
): Promise<MarkmapLike> {
  const view = await import("markmap-view");
  const Markmap = view.Markmap as {
    create: (
      el: SVGSVGElement,
      options: Record<string, unknown> | null,
      data: INode
    ) => MarkmapLike;
  };
  const cs =
    typeof window !== "undefined"
      ? getComputedStyle(document.documentElement)
      : null;
  const color = cs?.getPropertyValue("--accent").trim() || "#4c8c2b";
  const ink = cs?.getPropertyValue("--ink").trim() || "#1a1a1a";
  const mm = Markmap.create(
    svg,
    {
      autoFit: true,
      pan: true,
      zoom: opts.zoom ?? false,
      duration: 300,
      color: () => color,
      paddingX: 12,
      style: (id: string) =>
        `#${id} a { color: ${ink}; } #${id} foreignObject { color: ${ink}; }`,
    },
    root
  );
  return mm;
}
