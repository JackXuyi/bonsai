// persona-3d L7：FaceState → 托盘 PNG 字节（无路径、无远程 URL 当图标权威）。
import type { FaceState } from "@/lib/types";
import { traySetFaceIcon } from "@/lib/commands";
import { ensureBakeFrames, getBakeFrame } from "@/components/face/model3d/frameCache";

const DATA_PNG = "data:image/png;base64,";

/** dataURL → bytes；非 data PNG 返回 null（交给 loadPngBytes）。 */
export function decodeDataPngUrl(src: string): Uint8Array | null {
  if (!src.startsWith(DATA_PNG)) return null;
  try {
    const b64 = src.slice(DATA_PNG.length);
    const bin = atob(b64);
    const out = new Uint8Array(bin.length);
    for (let i = 0; i < bin.length; i++) out[i] = bin.charCodeAt(i);
    return out;
  } catch {
    return null;
  }
}

/** 同源相对路径或 dataURL → PNG 字节；其它协议拒绝。 */
export async function loadPngBytes(src: string): Promise<Uint8Array | null> {
  const fromData = decodeDataPngUrl(src);
  if (fromData) return fromData;
  if (!src.startsWith("/")) return null;
  try {
    const res = await fetch(src, { cache: "force-cache" });
    if (!res.ok) return null;
    const buf = await res.arrayBuffer();
    const bytes = new Uint8Array(buf);
    // 粗检 magic，细检在 Rust
    if (
      bytes.length < 8 ||
      bytes[0] !== 0x89 ||
      bytes[1] !== 0x50 ||
      bytes[2] !== 0x4e ||
      bytes[3] !== 0x47
    ) {
      return null;
    }
    return bytes;
  } catch {
    return null;
  }
}

export async function pushTrayFaceIcon(state: FaceState): Promise<void> {
  await ensureBakeFrames();
  const src = getBakeFrame(state);
  const bytes = await loadPngBytes(src);
  if (!bytes || bytes.length === 0) {
    await traySetFaceIcon(null);
    return;
  }
  try {
    await traySetFaceIcon(Array.from(bytes));
  } catch {
    await traySetFaceIcon(null).catch(() => {});
  }
}
