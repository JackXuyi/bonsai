// spec-l3：尝试加载定制 GLB；失败返回 null（调用方回落占位）。
import {
  AmbientLight,
  AnimationMixer,
  Box3,
  Color,
  DirectionalLight,
  Group,
  HemisphereLight,
  LoopOnce,
  LoopRepeat,
  Mesh,
  MeshStandardMaterial,
  Object3D,
  PerspectiveCamera,
  Raycaster,
  Scene,
  Vector2,
  Vector3,
} from "three";
import { GLTFLoader } from "three/examples/jsm/loaders/GLTFLoader.js";
import type { Model3DCue } from "./mapping";
import { applyMorphTargets, morphNamesFromManifest } from "./glbMorph";
import { FATFISH_3D, resolveHitPart, type Model3DManifest } from "./manifest";
import type { HitPart, Model3DSceneHandle } from "./sceneHandle";
import { STUDIO } from "./studio";
import type { Model3DClip } from "./mapping";

const LOOK_LIMIT = 0.35;

function findNode(root: Object3D, name: string | undefined): Object3D | null {
  if (!name) return null;
  let found: Object3D | null = null;
  root.traverse((o) => {
    if (!found && o.name === name) found = o;
  });
  return found;
}

function collectPickables(
  root: Object3D,
  hitMeshes: Model3DManifest["hitMeshes"],
): Mesh[] {
  const named: Mesh[] = [];
  root.traverse((o) => {
    if (!(o instanceof Mesh)) return;
    const part = resolveHitPart(o.name, hitMeshes);
    if (part) {
      o.userData.hitPart = part;
      named.push(o);
    }
  });
  if (named.length) return named;
  root.traverse((o) => {
    if (o instanceof Mesh) {
      o.userData.hitPart = "body" satisfies HitPart;
      named.push(o);
    }
  });
  return named;
}

function tintMeshes(meshes: Mesh[], cue: Model3DCue, dormant: boolean) {
  for (const m of meshes) {
    const mat = m.material;
    if (!mat || Array.isArray(mat)) continue;
    if (!(mat instanceof MeshStandardMaterial)) continue;
    if (!mat.userData._baseColor) {
      mat.userData._baseColor = mat.color.clone();
    }
    mat.color.copy(mat.userData._baseColor);
    // 无 morph 时用 tint 轻偏色提示状态
    mat.color.lerp(new Color(cue.tint), 0.35);
    if (dormant) mat.color.offsetHSL(0, -0.35, 0.05);
    mat.transparent = dormant;
    mat.opacity = dormant ? 0.75 : 1;
  }
}

/** HEAD 探测：存在则可加载；404/网络错 → false。 */
export async function probeGlbUrl(url: string): Promise<boolean> {
  try {
    const res = await fetch(url, { method: "HEAD", cache: "no-store" });
    if (res.ok) return true;
    // 部分静态服对 HEAD 不友好，再试 Range GET
    if (res.status === 405 || res.status === 501) {
      const g = await fetch(url, {
        method: "GET",
        headers: { Range: "bytes=0-0" },
        cache: "no-store",
      });
      return g.ok || g.status === 206;
    }
    return false;
  } catch {
    return false;
  }
}

export async function tryCreateGlbScene(
  aspect: number,
  manifest: Model3DManifest = FATFISH_3D,
): Promise<Model3DSceneHandle | null> {
  const ok = await probeGlbUrl(manifest.modelUrl);
  if (!ok) return null;

  let gltf;
  try {
    const loader = new GLTFLoader();
    gltf = await loader.loadAsync(manifest.modelUrl);
  } catch {
    return null;
  }

  const scene = new Scene();
  // Live 透明底，与占位 / studio 一致（Bake 另走 passport）
  scene.background = null;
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

  const root = new Group();
  root.add(gltf.scene);
  scene.add(root);

  // 归一化到约单位球大小
  const box = new Box3().setFromObject(root);
  const size = new Vector3();
  box.getSize(size);
  const maxDim = Math.max(size.x, size.y, size.z, 0.001);
  const baseScale = 1.2 / maxDim;
  root.scale.setScalar(baseScale);
  box.setFromObject(root);
  const center = new Vector3();
  box.getCenter(center);
  root.position.sub(center);
  root.position.y += 0.05;

  const pickables = collectPickables(gltf.scene, manifest.hitMeshes);
  const headNode =
    findNode(gltf.scene, manifest.headNode) ??
    findNode(gltf.scene, manifest.hitMeshes.head ?? "") ??
    null;

  const mixer = gltf.animations.length
    ? new AnimationMixer(gltf.scene)
    : null;
  const clipsByName = new Map(
    gltf.animations.map((c) => [c.name, c] as const),
  );
  const idleName = manifest.clips.idle;
  if (mixer && idleName && clipsByName.has(idleName)) {
    mixer.clipAction(clipsByName.get(idleName)!).play();
  }

  const raycaster = new Raycaster();
  const lookAim = new Vector3();
  const knownMorphs = morphNamesFromManifest(manifest.morphs);
  let hover: HitPart | null = null;
  let patUntil = 0;
  let resetUntil = 0;
  let lookNdc: Vector2 | null = null;
  let lastClock = performance.now();
  let lastMorph = "";
  let lastClipKey = "";

  function applyHover() {
    for (const m of pickables) {
      const mat = m.material;
      if (!mat || Array.isArray(mat)) continue;
      if (!(mat instanceof MeshStandardMaterial)) continue;
      const part = m.userData.hitPart as HitPart;
      mat.emissive.setHex(hover === part ? 0x224466 : 0x000000);
      mat.emissiveIntensity = hover === part ? 0.35 : 0;
    }
  }

  function playClip(name: string | undefined, once = true) {
    if (!mixer || !name || !clipsByName.has(name)) return;
    const action = mixer.clipAction(clipsByName.get(name)!);
    action.reset();
    action.setLoop(once ? LoopOnce : LoopRepeat, once ? 1 : Infinity);
    action.clampWhenFinished = once;
    action.play();
  }

  function applyClip(clipKey: Model3DClip | "idle") {
    if (clipKey === lastClipKey) return;
    lastClipKey = clipKey;
    if (clipKey === "idle") {
      playClip(manifest.clips.idle, false);
      return;
    }
    playClip(manifest.clips[clipKey], true);
  }

  return {
    scene,
    camera,
    root,
    asset: "glb",
    setCue(cue, dormant) {
      tintMeshes(pickables, cue, dormant);
      if (cue.morph !== lastMorph) {
        lastMorph = cue.morph;
        applyMorphTargets(gltf.scene, cue.morph, knownMorphs);
      }
      applyClip(cue.clip ?? "idle");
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
      playClip(manifest.clips.pat, true);
    },
    pulseReset() {
      resetUntil = performance.now() + 900;
      lookNdc = null;
      playClip(manifest.clips.reset_pose, true);
    },
    pick(ndc) {
      raycaster.setFromCamera(ndc, camera);
      const hits = raycaster.intersectObjects(pickables, true);
      if (!hits.length) return null;
      let o: Object3D | null = hits[0].object;
      while (o) {
        if (o.userData.hitPart) return o.userData.hitPart as HitPart;
        o = o.parent;
      }
      return "body";
    },
    tick(t) {
      const now = performance.now();
      const dt = Math.min(0.05, (now - lastClock) / 1000);
      lastClock = now;
      mixer?.update(dt);

      const resetting = now < resetUntil;
      const breath = resetting ? 0 : Math.sin(t * 1.6) * 0.015;
      let s = 1 + breath * 0.25;
      if (now < patUntil) s *= 1.04;
      if (resetting) s *= 0.96;
      root.scale.setScalar(baseScale * s);

      const lookTarget = headNode;
      if (resetting) {
        if (lookTarget) lookTarget.rotation.x += (0.2 - lookTarget.rotation.x) * 0.12;
        return;
      }
      if (lookTarget && lookNdc) {
        lookAim.set(lookNdc.x * 0.8, lookNdc.y * 0.5, 0.6);
        const tx = Math.max(-LOOK_LIMIT, Math.min(LOOK_LIMIT, lookAim.x * 0.5));
        const ty = Math.max(-LOOK_LIMIT, Math.min(LOOK_LIMIT, lookAim.y * 0.4));
        lookTarget.rotation.y += (tx - lookTarget.rotation.y) * 0.12;
        lookTarget.rotation.x += (-ty - lookTarget.rotation.x) * 0.12;
      } else if (lookTarget) {
        lookTarget.rotation.y *= 0.9;
        lookTarget.rotation.x *= 0.9;
      }
    },
    dispose() {
      mixer?.stopAllAction();
      gltf.scene.traverse((o) => {
        if (o instanceof Mesh) {
          o.geometry.dispose();
          const mat = o.material;
          if (Array.isArray(mat)) mat.forEach((m) => m.dispose());
          else mat?.dispose();
        }
      });
    },
  };
}
