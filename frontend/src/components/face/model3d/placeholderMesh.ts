// plan-persona-3d v3 §0.1.6：程序化准大肥鱼（鲸女仆剪影）。非品牌贴图拓印。
import {
  Color,
  Group,
  Mesh,
  MeshStandardMaterial,
  SphereGeometry,
  type BufferGeometry,
} from "three";
import type { HitPart } from "./sceneHandle";

const NAVY = 0x2c4f9a;
const HAIR = 0x4a7fd4;
const HAIR_TIP = 0x6ec4ef;
const WHITE = 0xf4f7fb;
const BLUSH = 0xf0a0b5;
const PUPIL = 0x1b2f55;
const HIGHLIGHT = 0xffffff;

export interface FatfishPlaceholder {
  root: Group;
  head: Group;
  tail: Group;
  pickables: Mesh[];
  materials: MeshStandardMaterial[];
  /** 情绪 tint：轻混到发/衣，不毁掉固有色 */
  applyTint: (hex: string, dormant: boolean) => void;
  dispose: () => void;
}

function mat(
  color: number,
  opts?: { roughness?: number; metalness?: number; flat?: boolean },
): MeshStandardMaterial {
  return new MeshStandardMaterial({
    color,
    roughness: opts?.roughness ?? 0.72,
    metalness: opts?.metalness ?? 0.02,
    flatShading: opts?.flat ?? false,
  });
}

function ball(
  r: number,
  m: MeshStandardMaterial,
  seg = 20,
): Mesh {
  return new Mesh(new SphereGeometry(r, seg, Math.max(12, (seg * 3) / 4)), m);
}

function tag(mesh: Mesh, part: HitPart) {
  mesh.userData.hitPart = part;
  return mesh;
}

/** 组装可读剪影：头+耳鳍+尾+发箍+嵌眼。 */
export function buildFatfishPlaceholder(): FatfishPlaceholder {
  const root = new Group();
  const geos: BufferGeometry[] = [];
  const materials: MeshStandardMaterial[] = [];
  const pickables: Mesh[] = [];

  const bodyMat = mat(NAVY, { roughness: 0.78 });
  const apronMat = mat(WHITE, { roughness: 0.65 });
  const hairMat = mat(HAIR, { roughness: 0.7 });
  const tipMat = mat(HAIR_TIP, { roughness: 0.68 });
  const whiteMat = mat(WHITE, { roughness: 0.55 });
  const blushMat = mat(BLUSH, { roughness: 0.85 });
  const pupilMat = mat(PUPIL, { roughness: 0.45 });
  const hiMat = mat(HIGHLIGHT, { roughness: 0.3 });
  materials.push(
    bodyMat,
    apronMat,
    hairMat,
    tipMat,
    whiteMat,
    blushMat,
    pupilMat,
    hiMat,
  );

  const bodyBase = bodyMat.color.clone();
  const hairBase = hairMat.color.clone();

  // —— 身体（女仆上身）——
  const torso = tag(ball(0.42, bodyMat, 28), "body");
  torso.scale.set(1.05, 0.95, 0.78);
  torso.position.set(0, -0.18, 0);
  geos.push(torso.geometry);

  const apron = tag(ball(0.28, apronMat, 18), "body");
  apron.scale.set(0.85, 0.9, 0.35);
  apron.position.set(0, -0.12, 0.28);
  geos.push(apron.geometry);

  const bow = tag(ball(0.07, bodyMat, 12), "body");
  bow.scale.set(1.4, 0.7, 0.6);
  bow.position.set(0, 0.08, 0.36);
  geos.push(bow.geometry);

  // —— 头组（lookAt）——
  const head = new Group();
  head.position.set(0, 0.28, 0.02);

  const cranium = tag(ball(0.36, hairMat, 28), "head");
  cranium.scale.set(1.05, 1.0, 0.95);
  geos.push(cranium.geometry);

  const bang = tag(ball(0.22, tipMat, 16), "head");
  bang.scale.set(1.3, 0.55, 0.7);
  bang.position.set(0, 0.12, 0.22);
  geos.push(bang.geometry);

  const ahoge = tag(ball(0.08, tipMat, 10), "head");
  ahoge.scale.set(0.45, 1.6, 0.45);
  ahoge.position.set(0.06, 0.42, 0.02);
  ahoge.rotation.z = -0.35;
  geos.push(ahoge.geometry);

  // 耳鳍（左右各建，避免 clone 共享 geometry 双 dispose）
  function fin(side: -1 | 1): { outer: Mesh; inner: Mesh } {
    const outer = tag(ball(0.16, hairMat, 14), "head");
    outer.scale.set(1.5, 0.45, 0.85);
    outer.position.set(0.42 * side, 0.06, 0.0);
    outer.rotation.z = -0.15 * side;
    geos.push(outer.geometry);
    const inner = tag(ball(0.1, whiteMat, 10), "head");
    inner.scale.set(1.2, 0.35, 0.6);
    inner.position.set(0.4 * side, 0.04, 0.04);
    geos.push(inner.geometry);
    return { outer, inner };
  }
  const finL = fin(-1);
  const finR = fin(1);

  // 发箍
  const band = tag(ball(0.34, whiteMat, 16), "head");
  band.scale.set(1.08, 0.18, 1.0);
  band.position.set(0, 0.22, 0.0);
  geos.push(band.geometry);
  const bandBow = tag(ball(0.06, tipMat, 10), "head");
  bandBow.position.set(0.28, 0.24, 0.12);
  geos.push(bandBow.geometry);

  // 脸：嵌眼（非外挂白球）
  const facePlate = tag(ball(0.22, tipMat, 16), "face");
  facePlate.scale.set(1.1, 0.85, 0.45);
  facePlate.position.set(0, -0.02, 0.28);
  // 用略浅发色当肤感底
  facePlate.material = mat(0xd4e8f8, { roughness: 0.6 });
  materials.push(facePlate.material as MeshStandardMaterial);
  geos.push(facePlate.geometry);

  function eye(x: number): Group {
    const g = new Group();
    g.position.set(x, 0.02, 0.38);
    const white = tag(ball(0.075, whiteMat, 12), "face");
    white.scale.set(1.0, 1.15, 0.45);
    const pupil = tag(ball(0.04, pupilMat, 10), "face");
    pupil.position.set(0.008, 0.0, 0.03);
    const hi = tag(ball(0.015, hiMat, 8), "face");
    hi.position.set(0.018, 0.018, 0.045);
    const blush = tag(ball(0.035, blushMat, 8), "face");
    blush.position.set(0.07 * Math.sign(x || 1), -0.06, 0.02);
    blush.scale.set(1.2, 0.7, 0.4);
    g.add(white, pupil, hi, blush);
    geos.push(white.geometry, pupil.geometry, hi.geometry, blush.geometry);
    pickables.push(white, pupil, blush);
    return g;
  }

  const hitHead = tag(ball(0.38, hairMat, 16), "head");
  hitHead.material = mat(HAIR, { roughness: 1 });
  (hitHead.material as MeshStandardMaterial).transparent = true;
  (hitHead.material as MeshStandardMaterial).opacity = 0.01;
  materials.push(hitHead.material as MeshStandardMaterial);
  geos.push(hitHead.geometry);

  head.add(
    cranium,
    bang,
    ahoge,
    finL.outer,
    finL.inner,
    finR.outer,
    finR.inner,
    band,
    bandBow,
    facePlate,
    eye(-0.11),
    eye(0.11),
    hitHead,
  );

  // —— 鲸尾 ——
  const tail = new Group();
  tail.position.set(0, -0.28, -0.35);
  const tailBase = tag(ball(0.18, bodyMat, 14), "body");
  tailBase.scale.set(0.7, 0.7, 1.4);
  tailBase.rotation.x = 0.6;
  geos.push(tailBase.geometry);
  const fluke = tag(ball(0.16, hairMat, 12), "body");
  fluke.scale.set(1.6, 0.35, 0.7);
  fluke.position.set(0, 0.12, -0.28);
  fluke.rotation.x = 0.3;
  geos.push(fluke.geometry);
  tail.add(tailBase, fluke);

  root.add(torso, apron, bow, head, tail);

  pickables.push(
    torso,
    apron,
    bow,
    cranium,
    bang,
    ahoge,
    finL.outer,
    finR.outer,
    band,
    facePlate,
    hitHead,
    tailBase,
    fluke,
  );

  const faceSkin = facePlate.material as MeshStandardMaterial;
  const faceBase = faceSkin.color.clone();

  return {
    root,
    head,
    tail,
    pickables,
    materials,
    applyTint(hex, dormant) {
      const mood = new Color(hex);
      bodyMat.color.copy(bodyBase).lerp(mood, 0.28);
      hairMat.color.copy(hairBase).lerp(mood, 0.22);
      tipMat.color.copy(hairBase).lerp(mood, 0.18).offsetHSL(0, 0, 0.08);
      faceSkin.color.copy(faceBase);
      if (dormant) {
        bodyMat.color.offsetHSL(0, -0.35, 0.06);
        hairMat.color.offsetHSL(0, -0.3, 0.05);
        tipMat.color.offsetHSL(0, -0.28, 0.04);
        bodyMat.transparent = true;
        hairMat.transparent = true;
        tipMat.transparent = true;
        bodyMat.opacity = 0.78;
        hairMat.opacity = 0.82;
        tipMat.opacity = 0.82;
      } else {
        bodyMat.transparent = false;
        hairMat.transparent = false;
        tipMat.transparent = false;
        bodyMat.opacity = 1;
        hairMat.opacity = 1;
        tipMat.opacity = 1;
      }
    },
    dispose() {
      for (const g of geos) g.dispose();
      for (const m of materials) m.dispose();
    },
  };
}
