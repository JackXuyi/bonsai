// 摄影棚常量（plan-persona-3d v3）：Live / Bake / Pet 共用机位与光。
export const STUDIO = {
  /** 展示角 yaw（弧度） */
  defaultYaw: 0.22 as number,
  camera: {
    fov: 32,
    near: 0.1,
    far: 100,
    /** Live 大舞台 */
    live: { x: 0, y: 0.22, z: 2.55, lookY: 0.12 },
    /** 证件照 / Bake */
    passport: { x: 0, y: 0.18, z: 2.05, lookY: 0.14 },
  },
  lights: {
    ambient: 0.62,
    hemiSky: 0xfff6ea,
    hemiGround: 0xd8e4f5,
    hemiIntensity: 0.45,
    key: 0.9,
    keyPos: [2.2, 3.2, 3.5] as const,
    fill: 0.28,
    fillPos: [-2.0, 1.2, 2.0] as const,
  },
  /** Bake 不透明底（托盘可读）；Live 用透明 */
  bakeClear: 0xfffdf8,
} as const;
