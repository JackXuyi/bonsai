# spec-l7 — 托盘烘焙图标

> 依赖：[`spec-l6-bake-avatars.md`](spec-l6-bake-avatars.md)。对应 [`plan-persona-3d/v2`](../../plan-persona-3d/v2/index.md) §3.2–3.3 / §9 L7。

## 1. 范围

| 做 | 不做 |
|---|---|
| `tray_set_face_icon`：前端传 **PNG 原始字节**；Rust 校验后 `set_icon` | 前端传路径 / 任意 URL |
| FaceState 变化防抖（~400ms）推送烘焙帧或 PNG 回落 | 写 `$APPDATA/face_bake`（本 L7 不扩 fs scope） |
| macOS：角色彩色图 `icon_as_template=false`；回落默认托盘恢复 template | 托盘内 WebGL |
| 失败 / 空载荷 → 回落 `icons/tray.png` | 改托盘点击显窗语义 |

## 2. 攻击面（PR 必写）

- 入参仅 `Option<Vec<u8>>`（PNG magic + 解码）。
- 上限：边长 ≤ **256**；文件 ≤ **256 KiB**。
- **禁止**路径、远程 URL、未校验 raw。
- 不新增 capability / asset scope。

## 3. 模块

| 路径 | 职责 |
|---|---|
| `tray/face_icon.rs` | 校验 + `tray_set_face_icon` + 回落默认图 |
| `lib.rs` | 注册 command |
| `commands.ts` | `traySetFaceIcon` |
| `lib/trayFaceIcon.ts` | dataURL/`/` 路径 → bytes；防抖 sync |
| `useTrayFaceIcon` / AppShell | 订阅 `faceState` |

## 4. 验收

- [x] 校验单测：超限 / 非 PNG 拒绝；合法 PNG 通过
- [x] 前端：非 Tauri 不 invoke；防抖辅助可测
- [ ] 真机：表情变 → 托盘变；失败仍见默认托盘；macOS 彩色可读
- [x] 单文件 ≤700 行
