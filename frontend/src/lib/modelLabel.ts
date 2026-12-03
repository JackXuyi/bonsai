// 模型短名（Composer ModelChip / 设置索引共用）。

export function modelShortLabel(
  loaded: boolean,
  provider: string,
  localModel: string,
  activeId: string,
  cloudEntries: { id: string; name: string }[]
): string {
  if (!loaded) return "连接中…";
  if (provider === "cloud") {
    const entry = cloudEntries.find((e) => `cloud:${e.id}` === activeId);
    return entry?.name ?? "未选择";
  }
  const tag = localModel || activeId.replace(/^ollama:/, "");
  if (!tag) return "未选择";
  if (tag.length <= 14) return tag;
  return `${tag.slice(0, 12)}…`;
}

export function modelIndexStatus(
  loaded: boolean,
  provider: string,
  localModel: string,
  activeId: string,
  cloudEntries: { id: string; name: string }[]
): string {
  const short = modelShortLabel(
    loaded,
    provider,
    localModel,
    activeId,
    cloudEntries
  );
  if (!loaded) return short;
  const source = provider === "cloud" ? "云端" : "本地";
  return `${source} · ${short}`;
}
