// 摄影棚常量（plan-persona-3d v3）：Live / Bake / Pet 共用机位与光。
export type StudioCameraSlot = {
  x: number;
  y: number;
  z: number;
  lookY: number;
};

export const STUDIO = {
  /** 展示角 yaw（弧度） */
  defaultYaw: 0.22 as number,
  camera: {
    fov: 30,
    near: 0.1,
    far: 100,
    /** Live：Q 版大头模偏胸肩以上，少露脚 */
    live: { x: 0, y: 0.42, z: 2.45, lookY: 0.38 },
    /** ChatPet：拉近脸肩 */
    pet: { x: 0, y: 0.5, z: 1.95, lookY: 0.48 },
    /** 证件照 / Bake */
    passport: { x: 0, y: 0.48, z: 2.05, lookY: 0.42 },
  },
  lights: {
    /** toon 宜对比清晰，少环境糊光 */
    ambient: 0.42,
    hemiSky: 0xfff4e8,
    hemiGround: 0xc8d6ea,
    hemiIntensity: 0.35,
    key: 1.15,
    keyPos: [2.4, 3.4, 3.2] as const,
    fill: 0.35,
    fillPos: [-2.2, 1.4, 2.2] as const,
  },
  /** Bake 不透明底（托盘可读）；Live 用透明 */
  bakeClear: 0xfffdf8,
} as const;

/** 按交互模式套 Live / Pet 机位（Bake 仍走 passport）。 */
export function applyStudioCamera(
  camera: {
    position: { set: (x: number, y: number, z: number) => void };
    lookAt: (x: number, y: number, z: number) => void;
    updateProjectionMatrix: () => void;
  },
  slot: StudioCameraSlot,
) {
  camera.position.set(slot.x, slot.y, slot.z);
  camera.lookAt(0, slot.lookY, 0);
  camera.updateProjectionMatrix();
}
