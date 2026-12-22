// 本地模型按所属公司分组。tag 前缀是稳定标识；目录 note 只作文案，不当分组源。

const VENDOR_ORDER = ["阿里", "Google", "Meta", "DeepSeek", "其他"] as const;

export type ModelVendor = (typeof VENDOR_ORDER)[number];

export function modelVendor(tag: string): ModelVendor {
  const family = tag.trim().toLowerCase().replace(/:latest$/, "").split(":")[0] ?? "";
  if (family.startsWith("qwen")) return "阿里";
  if (family.startsWith("gemma")) return "Google";
  if (family.startsWith("llama")) return "Meta";
  if (family.startsWith("deepseek")) return "DeepSeek";
  return "其他";
}

export function groupByVendor<T>(
  items: T[],
  tagOf: (item: T) => string,
): { vendor: ModelVendor; items: T[] }[] {
  const buckets = new Map<ModelVendor, T[]>();
  for (const item of items) {
    const vendor = modelVendor(tagOf(item));
    const list = buckets.get(vendor);
    if (list) list.push(item);
    else buckets.set(vendor, [item]);
  }
  return VENDOR_ORDER.flatMap((vendor) => {
    const grouped = buckets.get(vendor);
    return grouped ? [{ vendor, items: grouped }] : [];
  });
}
