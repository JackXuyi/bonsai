// P3：GLB morphTarget 按 cue 切换；缺 morph 时静默（仍可靠 tint）。
import { Mesh, type Object3D } from "three";

export function morphNamesFromManifest(
  morphs: Partial<Record<string, string>>,
): string[] {
  const out: string[] = [];
  for (const v of Object.values(morphs)) {
    if (typeof v === "string" && v && !out.includes(v)) out.push(v);
  }
  return out;
}

/** 将已知 morph 清零后，把 activeName 拉到 1（无字典项则 noop）。 */
export function applyMorphTargets(
  root: Object3D,
  activeName: string | undefined,
  knownNames: readonly string[],
): void {
  root.traverse((o) => {
    if (!(o instanceof Mesh)) return;
    const dict = o.morphTargetDictionary;
    const infl = o.morphTargetInfluences;
    if (!dict || !infl) return;
    for (const name of knownNames) {
      const i = dict[name];
      if (i !== undefined) infl[i] = 0;
    }
    if (activeName != null && dict[activeName] !== undefined) {
      infl[dict[activeName]] = 1;
    }
  });
}
