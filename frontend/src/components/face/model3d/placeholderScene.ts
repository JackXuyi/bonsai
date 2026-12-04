// L0/L1 + v3 P0：程序化准大肥鱼场景（定制 GLB 前）。纯 three，无 React。
import {
  AmbientLight,
  Color,
  DirectionalLight,
  HemisphereLight,
  PerspectiveCamera,
  Raycaster,
  Scene,
  Vector2,
  Vector3,
  WebGLRenderer,
} from "three";
import { buildFatfishPlaceholder } from "./placeholderMesh";
import type { HitPart, Model3DSceneHandle } from "./sceneHandle";
import { STUDIO } from "./studio";

export type { HitPart } from "./sceneHandle";

const LOOK_LIMIT = 0.35;

export function createPlaceholderScene(
  aspect: number,
  opts?: { transparent?: boolean },
): Model3DSceneHandle {
  const transparent = opts?.transparent !== false;
  const scene = new Scene();
  scene.background = transparent ? null : new Color(STUDIO.bakeClear);

  const cam = STUDIO.camera.live;
  const camera = new PerspectiveCamera(
    STUDIO.camera.fov,
    aspect,
    STUDIO.camera.near,
    STUDIO.camera.far,
  );
  camera.position.set(cam.x, cam.y, cam.z);
  camera.lookAt(0, cam.lookY, 0);

  const L = STUDIO.lights;
  scene.add(new AmbientLight(0xffffff, L.ambient));
  scene.add(new HemisphereLight(L.hemiSky, L.hemiGround, L.hemiIntensity));
  const key = new DirectionalLight(0xfff8f0, L.key);
  key.position.set(...L.keyPos);
  const fill = new DirectionalLight(0xe8f0ff, L.fill);
  fill.position.set(...L.fillPos);
  scene.add(key, fill);

  const fish = buildFatfishPlaceholder();
  const root = fish.root;
  scene.add(root);

  const raycaster = new Raycaster();
  const lookAim = new Vector3();
  let hover: HitPart | null = null;
  let patUntil = 0;
  let resetUntil = 0;
  let lookNdc: Vector2 | null = null;

  function applyHover() {
    for (const m of fish.pickables) {
      const mat = m.material;
      if (!mat || Array.isArray(mat) || !("emissive" in mat)) continue;
      const std = mat as import("three").MeshStandardMaterial;
      const part = m.userData.hitPart as HitPart;
      std.emissive.setHex(hover === part ? 0x335577 : 0x000000);
      std.emissiveIntensity = hover === part ? 0.28 : 0;
    }
  }

  return {
    scene,
    camera,
    root,
    asset: "placeholder",
    setCue(cue, dormant) {
      fish.applyTint(cue.tint, dormant);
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
      const hits = raycaster.intersectObjects(fish.pickables, false);
      if (!hits.length) return null;
      return (hits[0].object.userData.hitPart as HitPart) ?? null;
    },
    tick(t) {
      const now = performance.now();
      const resetting = now < resetUntil;
      const breath = resetting ? 0 : Math.sin(t * 1.55) * 0.018;
      root.position.y = breath;
      let s = 1 + breath * 0.3;
      if (now < patUntil) s *= 1.05;
      if (resetting) s *= 0.95;
      root.scale.setScalar(s);

      // 尾轻摆
      fish.tail.rotation.y = resetting ? 0 : Math.sin(t * 2.1) * 0.12;
      fish.tail.rotation.x = 0.15 + Math.sin(t * 1.7) * 0.04;

      if (resetting) {
        fish.head.rotation.y *= 0.85;
        fish.head.rotation.x += (0.2 - fish.head.rotation.x) * 0.15;
        root.rotation.z = Math.sin(t * 8) * 0.012;
        return;
      }
      root.rotation.z *= 0.9;

      if (lookNdc) {
        lookAim.set(lookNdc.x * 0.8, lookNdc.y * 0.5, 0.6);
        const tx = Math.max(-LOOK_LIMIT, Math.min(LOOK_LIMIT, lookAim.x * 0.5));
        const ty = Math.max(-LOOK_LIMIT, Math.min(LOOK_LIMIT, lookAim.y * 0.4));
        fish.head.rotation.y += (tx - fish.head.rotation.y) * 0.12;
        fish.head.rotation.x += (-ty - fish.head.rotation.x) * 0.12;
      } else {
        fish.head.rotation.y *= 0.9;
        fish.head.rotation.x *= 0.9;
      }
    },
    dispose() {
      fish.dispose();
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
  opts?: {
    preserveDrawingBuffer?: boolean;
    pixelRatio?: number;
    alpha?: boolean;
  },
): WebGLRenderer | null {
  try {
    const renderer = new WebGLRenderer({
      canvas,
      antialias: true,
      alpha: opts?.alpha ?? true,
      powerPreference: "low-power",
      preserveDrawingBuffer: opts?.preserveDrawingBuffer ?? false,
    });
    if (opts?.alpha ?? true) {
      renderer.setClearColor(0x000000, 0);
    }
    const pr =
      opts?.pixelRatio ??
      Math.min(typeof window !== "undefined" ? window.devicePixelRatio || 1 : 1, 2);
    renderer.setPixelRatio(pr);
    return renderer;
  } catch {
    return null;
  }
}
