# spec-p3 — 品牌 GLB 闸门（入库 · Bake 同源 · morph）

> 依赖：[`plan-persona-3d/v3`](../../plan-persona-3d/v3/index.md) §0.1.5 / §4 P3；工程承接 [spec-l3-fatfish-glb](spec-l3-fatfish-glb.md)。  
> 外发 brief：[`brief-fatfish-3d/v1`](../../brief-fatfish-3d/v1/index.md)。

## 1. 范围

| 做 | 不做 |
|---|---|
| 定制 GLB 落盘后替换占位为默认演出 | 用户上传任意 glTF |
| Bake **优先** `tryCreateGlbScene`，与 Live 同源 | 无资产时伪造品牌终态 |
| morph / clip 按 cue **边沿触发**（防每帧 reset） | Cubism / 远程模型 URL |
| LFS + NOTICE + 外发 brief | 改 Rust asset scope |

**品牌闸门**：仓库仍无 `model.glb` 时，本 spec **工程条款可合入**；「与 PNG 同一角色」待资产入库后勾。

## 2. 模块

| 路径 | 变更 |
|---|---|
| `bake.ts` | 先 GLB 后占位；passport 机位 |
| `glbMorph.ts` | morphTarget 切换 |
| `glbScene.ts` | setCue 边沿 morph/clip |
| `frameCache.ts` | `BAKE_CACHE_VERSION=v3-p3` |
| `.gitattributes` | `live3d/**/*.glb` → LFS |
| `brief-fatfish-3d/v1` | 外发建模 brief |
| `live3d/fatfish-3d/NOTICE.md` | 合同摘要表 |

## 3. 验收

### 工程（无 GLB 亦可）

- [x] 无 `model.glb`：Live / Bake 仍占位；不白屏  
- [x] Bake 代码路径优先探测 GLB  
- [x] morph 工具单测；clip 不在每帧 `reset`  
- [x] LFS attributes + brief + NOTICE 模板  
- [x] `tsc` + 相关 vitest；单文件 ≤700 行  

### 过渡 GLB（CC0 已入库 · 非品牌终态）

- [x] `model.glb` 本地存在；舞台可走 `data-asset="glb"`  
- [x] NOTICE 标明 413 Games Anime Maid · CC0；非大肥鱼终态  
- [ ] 七态 morph / clips（当前静模，靠 tint）  
- [ ] Bake 与 Live 同源（真机勾）  

### 品牌终态（定制大肥鱼）

- [ ] 与 fatfish PNG 可辨认为同一角色  
- [ ] Hit / lookAt / clips / 七态真机可感知  
- [ ] NOTICE 改为定制合同摘要；PR 含包体说明  
