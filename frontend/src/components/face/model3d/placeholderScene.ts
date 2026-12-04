// L0/L1 程序化占位角色（定制 GLB 交付前 / 加载失败）。纯 three 对象图，无 React。
import {
  AmbientLight,
  Color,
  DirectionalLight,
  Group,
  Mesh,
  MeshStandardMaterial,
  PerspectiveCamera,
  Raycaster,
  Scene,
  SphereGeometry,
  Vector2,
  Vector3,
  WebGLRenderer,
} from "three";
import type { HitPart, Model3DSceneHandle } from "./sceneHandle";

export type { HitPart } from "./sceneHandle";

const LOOK_LIMIT = 0.35;

export function createPlaceholderScene(aspect: number): Model3DSceneHandle {
  const scene = new Scene();
  scene.background = new Color(0xfffdf8);

  const camera = new PerspectiveCamera(35, aspect, 0.1, 100);
  camera.position.set(0, 0.15, 2.4);
  camera.lookAt(0, 0.05, 0);

  const ambient = new AmbientLight(0xffffff, 0.7);
  const key = new DirectionalLight(0xffffff, 0.85);
  key.position.set(2, 3, 4);
  scene.add(ambient, key);

  const root = new Group();
  scene.add(root);

  const bodyMat = new MeshStandardMaterial({
    color: 0x5b8def,
    roughness: 0.45,
    metalness: 0.05,
  });
  const body = new Mesh(new SphereGeometry(0.55, 32, 24), bodyMat);
  body.scale.set(1, 0.85, 0.95);
  body.position.y = 0.05;
  body.userData.hitPart = "body" satisfies HitPart;

  const head = new Group();
  head.position.set(0, 0.12, 0.15);

  const cheekMat = new MeshStandardMaterial({
    color: 0xffffff,
    roughness: 0.35,
  });
  const left = new Mesh(new SphereGeometry(0.12, 16, 12), cheekMat);
  left.position.set(-0.28, 0.0, 0.28);
  left.userData.hitPart = "face" satisfies HitPart;
  const right = left.clone();
  right.position.x = 0.28;
  right.userData.hitPart = "face";

  const eyeMat = new MeshStandardMaterial({ color: 0x2b2818, roughness: 0.8 });
  const eyeL = new Mesh(new SphereGeometry(0.06, 12, 10), eyeMat);
  eyeL.position.set(-0.16, 0.06, 0.36);
  eyeL.userData.hitPart = "head" satisfies HitPart;
  const eyeR = eyeL.clone();
  eyeR.position.x = 0.16;
  eyeR.userData.hitPart = "head";

  // 隐形头壳便于点到「头」
  const headShell = new Mesh(
    new SphereGeometry(0.32, 16, 12),
    new MeshStandardMaterial({
      color: 0x5b8def,
      transparent: true,
      opacity: 0.01,
      roughness: 1,
    }),
  );
  headShell.position.set(0, 0.02, 0.1);
  headShell.userData.hitPart = "head" satisfies HitPart;

  head.add(headShell, left, right, eyeL, eyeR);
  root.add(body, head);

  const pickables = [body, headShell, left, right, eyeL, eyeR];
  const raycaster = new Raycaster();
  const lookAim = new Vector3();

  let hover: HitPart | null = null;
  let patUntil = 0;
  let resetUntil = 0;
  let lookNdc: Vector2 | null = null;

  const mats = [bodyMat, cheekMat, eyeMat, headShell.material as MeshStandardMaterial];

  function applyHover() {
    for (const m of pickables) {
      const mat = m.material as MeshStandardMaterial;
      const part = m.userData.hitPart as HitPart;
      mat.emissive.setHex(hover === part ? 0x224466 : 0x000000);
      mat.emissiveIntensity = hover === part ? 0.35 : 0;
    }
  }

  return {
    scene,
    camera,
    root,
    asset: "placeholder",
    setCue(cue, dormant) {
      bodyMat.color.set(cue.tint);
      if (dormant) bodyMat.color.offsetHSL(0, -0.35, 0.05);
      bodyMat.transparent = dormant;
      bodyMat.opacity = dormant ? 0.75 : 1;
      (headShell.material as MeshStandardMaterial).color.copy(bodyMat.color);
    },
    setYaw(yaw) {
      root.rotation.y = yaw;
    },
    setLookTarget(ndc) {
      lookNdc = ndc;
    },
    setHover(part) {
      hover = part;
      applyHover();
    },
    pulsePat() {
      patUntil = performance.now() + 280;
    },
    pulseReset() {
      resetUntil = performance.now() + 900;
      lookNdc = null;
    },
    pick(ndc) {
      raycaster.setFromCamera(ndc, camera);
      const hits = raycaster.intersectObjects(pickables, false);
      if (!hits.length) return null;
      return (hits[0].object.userData.hitPart as HitPart) ?? null;
    },
    tick(t) {
      const now = performance.now();
      const resetting = now < resetUntil;
      const breath = resetting ? 0 : Math.sin(t * 1.6) * 0.02;
      root.position.y = breath;
      let s = 1 + breath * 0.35;
      if (now < patUntil) s *= 1.06;
      if (resetting) s *= 0.94;
      root.scale.setScalar(s);

      if (resetting) {
        head.rotation.y *= 0.85;
        head.rotation.x += (0.22 - head.rotation.x) * 0.15;
        root.rotation.z = Math.sin(t * 8) * 0.015;
        return;
      }
      root.rotation.z *= 0.9;

      if (lookNdc) {
        lookAim.set(lookNdc.x * 0.8, lookNdc.y * 0.5, 0.6);
        const tx = Math.max(-LOOK_LIMIT, Math.min(LOOK_LIMIT, lookAim.x * 0.5));
        const ty = Math.max(-LOOK_LIMIT, Math.min(LOOK_LIMIT, lookAim.y * 0.4));
        head.rotation.y += (tx - head.rotation.y) * 0.12;
        head.rotation.x += (-ty - head.rotation.x) * 0.12;
      } else {
        head.rotation.y *= 0.9;
        head.rotation.x *= 0.9;
      }
    },
    dispose() {
      for (const m of pickables) m.geometry.dispose();
      for (const mat of mats) mat.dispose();
    },
  };
}

/** 探测 WebGL；jsdom / 无 GPU 返回 false。 */
export function canCreateWebGL(): boolean {
  if (typeof document === "undefined") return false;
  if (typeof navigator !== "undefined" && /jsdom/i.test(navigator.userAgent)) {
    return false;
  }
  try {
    const c = document.createElement("canvas");
    const gl =
      c.getContext("webgl") ||
      c.getContext("webgl2") ||
      (c.getContext as (id: string) => RenderingContext | null)(
        "experimental-webgl",
      );
    return !!gl;
  } catch {
    return false;
  }
}

export function makeRenderer(
  canvas: HTMLCanvasElement,
  opts?: { preserveDrawingBuffer?: boolean; pixelRatio?: number },
): WebGLRenderer | null {
  try {
    const renderer = new WebGLRenderer({
      canvas,
      antialias: true,
      alpha: false,
      powerPreference: "low-power",
      preserveDrawingBuffer: opts?.preserveDrawingBuffer ?? false,
    });
    const pr =
      opts?.pixelRatio ??
      Math.min(typeof window !== "undefined" ? window.devicePixelRatio || 1 : 1, 2);
    renderer.setPixelRatio(pr);
    return renderer;
  } catch {
    return null;
  }
}
