// 准大肥鱼（对照 fatfish PNG）：露脸 · 大眼 · 发只包顶/后/侧 · 女仆箍 · 耳鳍。
// Toon 着色贴近二次元；禁止盖脸发壳 / Ready Player Me 远程人偶。
import {
  CapsuleGeometry,
  Color,
  DataTexture,
  Group,
  Mesh,
  MeshToonMaterial,
  NearestFilter,
  RGBAFormat,
  SphereGeometry,
  TorusGeometry,
  type BufferGeometry,
} from "three";
import type { HitPart } from "./sceneHandle";

const SKIN = 0xffe8dc;
const NAVY = 0x2b4d96;
const HAIR = 0x3d74c8;
const HAIR_TIP = 0x7fd0f0;
const WHITE = 0xf7f9fc;
const BLUSH = 0xf4a0b4;
const IRIS = 0x5b9aef;
const PUPIL = 0x15284a;
const LIP = 0xe892a0;

export interface FatfishPlaceholder {
  root: Group;
  head: Group;
  tail: Group;
  pickables: Mesh[];
  materials: MeshToonMaterial[];
  applyTint: (hex: string, dormant: boolean) => void;
  dispose: () => void;
}

/** 四阶 cel 渐变，给 MeshToonMaterial 用。 */
function toonGradient(): DataTexture {
  const steps = [0x555555, 0x999999, 0xdddddd, 0xffffff];
  const data = new Uint8Array(steps.length * 4);
  for (let i = 0; i < steps.length; i++) {
    const c = new Color(steps[i]);
    data[i * 4] = Math.round(c.r * 255);
    data[i * 4 + 1] = Math.round(c.g * 255);
    data[i * 4 + 2] = Math.round(c.b * 255);
    data[i * 4 + 3] = 255;
  }
  const tex = new DataTexture(data, steps.length, 1, RGBAFormat);
  tex.magFilter = NearestFilter;
  tex.minFilter = NearestFilter;
  tex.needsUpdate = true;
  return tex;
}

function mat(color: number, gradient: DataTexture): MeshToonMaterial {
  return new MeshToonMaterial({ color, gradientMap: gradient });
}

function track(
  mesh: Mesh,
  part: HitPart,
  geos: BufferGeometry[],
  pickables: Mesh[],
) {
  mesh.userData.hitPart = part;
  geos.push(mesh.geometry);
  pickables.push(mesh);
  return mesh;
}

function ball(r: number, m: MeshToonMaterial, seg = 24): Mesh {
  return new Mesh(new SphereGeometry(r, seg, Math.max(16, (seg * 3) / 4)), m);
}

function cap(r: number, len: number, m: MeshToonMaterial): Mesh {
  return new Mesh(new CapsuleGeometry(r, len, 8, 16), m);
}

export function buildFatfishPlaceholder(): FatfishPlaceholder {
  const root = new Group();
  const geos: BufferGeometry[] = [];
  const materials: MeshToonMaterial[] = [];
  const pickables: Mesh[] = [];
  const grad = toonGradient();

  const skinM = mat(SKIN, grad);
  const bodyM = mat(NAVY, grad);
  const apronM = mat(WHITE, grad);
  const hairM = mat(HAIR, grad);
  const tipM = mat(HAIR_TIP, grad);
  const whiteM = mat(WHITE, grad);
  const blushM = mat(BLUSH, grad);
  const irisM = mat(IRIS, grad);
  const pupilM = mat(PUPIL, grad);
  const hiM = mat(0xffffff, grad);
  const lipM = mat(LIP, grad);
  materials.push(
    skinM,
    bodyM,
    apronM,
    hairM,
    tipM,
    whiteM,
    blushM,
    irisM,
    pupilM,
    hiM,
    lipM,
  );

  const bodyBase = bodyM.color.clone();
  const hairBase = hairM.color.clone();
  const tipBase = tipM.color.clone();

  const put = (
    mesh: Mesh,
    part: HitPart,
    parent: Group,
  ) => {
    track(mesh, part, geos, pickables);
    parent.add(mesh);
    return mesh;
  };

  // —— 身体：短躯干 + 围裙（露脸优先，身体次之）——
  const torso = put(cap(0.2, 0.22, bodyM), "body", root);
  torso.scale.set(1.2, 1, 0.88);
  torso.position.set(0, -0.2, 0);

  const skirt = put(ball(0.26, bodyM, 20), "body", root);
  skirt.scale.set(1.2, 0.55, 0.95);
  skirt.position.set(0, -0.42, 0);

  const apron = put(ball(0.18, apronM, 16), "body", root);
  apron.scale.set(1.0, 1.15, 0.38);
  apron.position.set(0, -0.22, 0.18);

  const collar = put(ball(0.11, whiteM, 12), "body", root);
  collar.scale.set(1.35, 0.4, 1.05);
  collar.position.set(0, -0.02, 0.04);

  const gem = put(ball(0.045, tipM, 10), "body", root);
  gem.position.set(0, -0.06, 0.26);

  // 短臂贴身 + 白手套（对齐品牌）
  function arm(side: -1 | 1) {
    const g = new Group();
    g.position.set(0.26 * side, -0.08, 0.04);
    g.rotation.z = 0.55 * side;
    const upper = track(cap(0.05, 0.12, skinM), "body", geos, pickables);
    upper.position.y = -0.08;
    const glove = track(ball(0.075, whiteM, 12), "body", geos, pickables);
    glove.position.set(0, -0.2, 0.02);
    g.add(upper, glove);
    root.add(g);
  }
  arm(-1);
  arm(1);

  // —— 头：先露脸，发只盖顶/后/侧 ——
  const head = new Group();
  head.position.set(0, 0.28, 0);

  // 皮肤头（正面可见）
  const cranium = put(ball(0.36, skinM, 32), "head", head);
  cranium.scale.set(1.0, 1.02, 0.95);

  // 发帽：偏后上，不盖脸
  const hairCap = put(ball(0.38, hairM, 28), "head", head);
  hairCap.scale.set(1.12, 0.95, 1.05);
  hairCap.position.set(0, 0.1, -0.12);

  // 后脑发量
  const hairBack = put(ball(0.3, hairM, 18), "head", head);
  hairBack.scale.set(1.15, 1.05, 0.75);
  hairBack.position.set(0, 0.0, -0.32);

  // 刘海：两缕，中间留出额头/眼睛
  function bang(x: number, s: number) {
    const b = put(ball(0.12, tipM, 14), "head", head);
    b.scale.set(0.9 * s, 0.7, 0.55);
    b.position.set(x, 0.16, 0.28);
    return b;
  }
  bang(-0.14, 1.1);
  bang(0.14, 1.1);
  bang(0, 0.75).position.set(0, 0.2, 0.26);

  // 侧发帘（框脸，不挡眼）
  function lock(side: -1 | 1) {
    const a = put(cap(0.07, 0.2, hairM), "head", head);
    a.position.set(0.34 * side, -0.02, 0.06);
    a.rotation.z = 0.2 * side;
    const tip = put(ball(0.085, tipM, 12), "head", head);
    tip.position.set(0.36 * side, -0.2, 0.1);
  }
  lock(-1);
  lock(1);

  const ahoge = put(cap(0.03, 0.14, tipM), "head", head);
  ahoge.position.set(0.04, 0.44, -0.02);
  ahoge.rotation.z = -0.45;

  // 耳鳍 + 小结
  function fin(side: -1 | 1) {
    const outer = put(ball(0.14, hairM, 14), "head", head);
    outer.scale.set(1.6, 0.4, 0.95);
    outer.position.set(0.42 * side, 0.06, -0.04);
    outer.rotation.z = -0.25 * side;
    outer.rotation.y = 0.3 * side;
    const inner = put(ball(0.085, whiteM, 10), "head", head);
    inner.scale.set(1.3, 0.32, 0.7);
    inner.position.set(0.4 * side, 0.05, 0.02);
    const knot = put(ball(0.04, tipM, 8), "head", head);
    knot.position.set(0.38 * side, 0.12, 0.06);
  }
  fin(-1);
  fin(1);

  // 白女仆发箍
  const band = put(
    new Mesh(new TorusGeometry(0.33, 0.03, 8, 40), whiteM),
    "head",
    head,
  );
  band.rotation.x = Math.PI / 2.2;
  band.position.set(0, 0.22, -0.02);
  const bandBow = put(ball(0.05, tipM, 10), "head", head);
  bandBow.scale.set(1.4, 0.65, 0.7);
  bandBow.position.set(0.28, 0.24, 0.12);

  // —— 大眼（识别关键；贴在脸前）——
  function eye(x: number) {
    const g = new Group();
    g.position.set(x, 0.05, 0.32);
    const white = track(ball(0.11, whiteM, 16), "face", geos, pickables);
    white.scale.set(1.0, 1.15, 0.38);
    const iris = track(ball(0.07, irisM, 14), "face", geos, pickables);
    iris.position.set(0.008, -0.005, 0.03);
    iris.scale.set(1, 1.05, 0.5);
    const pupil = track(ball(0.038, pupilM, 10), "face", geos, pickables);
    pupil.position.set(0.012, -0.004, 0.045);
    const hi = track(ball(0.022, hiM, 8), "face", geos, pickables);
    hi.position.set(0.02, 0.025, 0.058);
    const hi2 = track(ball(0.01, hiM, 6), "face", geos, pickables);
    hi2.position.set(-0.015, -0.015, 0.055);
    const blush = track(ball(0.045, blushM, 8), "face", geos, pickables);
    blush.scale.set(1.3, 0.6, 0.3);
    blush.position.set(0.09 * Math.sign(x || 1), -0.09, 0.02);
    g.add(white, iris, pupil, hi, hi2, blush);
    head.add(g);
  }
  eye(-0.13);
  eye(0.13);

  const mouth = put(ball(0.03, lipM, 8), "face", head);
  mouth.scale.set(1.5, 0.4, 0.35);
  mouth.position.set(0, -0.1, 0.34);

  const hitMat = mat(HAIR, grad);
  hitMat.transparent = true;
  hitMat.opacity = 0.01;
  materials.push(hitMat);
  put(ball(0.4, hitMat, 12), "head", head);

  // —— 身后鲸尾 ——
  const tail = new Group();
  tail.position.set(0, -0.38, -0.3);
  const base = track(cap(0.09, 0.2, bodyM), "body", geos, pickables);
  base.rotation.x = 1.0;
  base.position.set(0, 0.04, -0.06);
  const fluke = track(ball(0.15, hairM, 12), "body", geos, pickables);
  fluke.scale.set(1.75, 0.3, 0.7);
  fluke.position.set(0, 0.14, -0.28);
  tail.add(base, fluke);

  root.add(head, tail);
  root.position.y = 0.06;

  return {
    root,
    head,
    tail,
    pickables,
    materials,
    applyTint(hex, dormant) {
      const mood = new Color(hex);
      bodyM.color.copy(bodyBase).lerp(mood, 0.22);
      hairM.color.copy(hairBase).lerp(mood, 0.18);
      tipM.color.copy(tipBase).lerp(mood, 0.14);
      skinM.color.setHex(SKIN);
      if (dormant) {
        for (const m of [bodyM, hairM, tipM, skinM]) {
          m.color.offsetHSL(0, -0.32, 0.05);
          m.transparent = true;
          m.opacity = 0.82;
        }
      } else {
        for (const m of [bodyM, hairM, tipM, skinM]) {
          m.transparent = false;
          m.opacity = 1;
        }
      }
    },
    dispose() {
      grad.dispose();
      for (const g of geos) g.dispose();
      for (const m of materials) m.dispose();
    },
  };
}
