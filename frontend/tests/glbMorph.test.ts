import { describe, expect, it } from "vitest";
import { Mesh, MeshStandardMaterial, SphereGeometry } from "three";
import {
  applyMorphTargets,
  morphNamesFromManifest,
} from "@/components/face/model3d/glbMorph";
import { FATFISH_3D } from "@/components/face/model3d/manifest";

describe("glbMorph", () => {
  it("从 manifest 收集 morph 名", () => {
    const names = morphNamesFromManifest(FATFISH_3D.morphs);
    expect(names).toContain("morph_calm");
    expect(names).toContain("morph_think");
    expect(names.length).toBe(7);
  });

  it("applyMorphTargets 切换 influence", () => {
    const geo = new SphereGeometry(1, 4, 4);
    // three 需要 morphAttributes 才启用 dictionary；手工挂字典测逻辑
    const mesh = new Mesh(geo, new MeshStandardMaterial());
    mesh.morphTargetDictionary = {
      morph_calm: 0,
      morph_think: 1,
    };
    mesh.morphTargetInfluences = [0, 0];

    applyMorphTargets(mesh, "morph_think", ["morph_calm", "morph_think"]);
    expect(mesh.morphTargetInfluences[0]).toBe(0);
    expect(mesh.morphTargetInfluences[1]).toBe(1);

    applyMorphTargets(mesh, "morph_calm", ["morph_calm", "morph_think"]);
    expect(mesh.morphTargetInfluences[0]).toBe(1);
    expect(mesh.morphTargetInfluences[1]).toBe(0);

    geo.dispose();
    (mesh.material as MeshStandardMaterial).dispose();
  });
});
