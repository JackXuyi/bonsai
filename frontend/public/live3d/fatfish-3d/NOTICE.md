# fatfish-3d — 许可与来源

本目录放 **本地** `model.glb`（禁止运行时拉远程模型 URL）。

| 组件 | 许可 |
|---|---|
| Three.js 引擎 | MIT（见 frontend 依赖） |
| 程序化占位网格（无 GLB / 加载失败时） | 本仓库自有几何 |
| **当前** `model.glb`（过渡素材） | **CC0 1.0**（见下） |
| 未来定制大肥鱼 GLB | **定制合同**（替换本文件摘要） |

## 当前过渡素材（CC0）

| 项 | 内容 |
|---|---|
| 名称 | Anime Maid Character（粉衣女仆） |
| 来源 | [413 Games @ itch.io](https://413games.itch.io/maid-character) |
| 许可 | [CC0 1.0 Universal](https://creativecommons.org/publicdomain/zero/1.0/) — 可商用、可改、可再分发；**无需署名** |
| 获取日 | 2026-12-04 |
| 规格 | 由官方 FBX + 分贴图本地转为单文件 GLB · 含 Idle 动画 · Mixamo 骨架 · 手绘分件贴图（脸/眼/发/衣） |
| 说明 | **不是**品牌大肥鱼终态（发色/服装与鲸女仆不同）；相对 AI 生成过渡模，脸部与部件贴图更清晰。鲸女仆定制模到货后整文件替换，并改写本 NOTICE。 |

## 硬约束

- **禁止** Cubism / Live2D Core；**禁止** Ready Player Me 等远程 avatar URL  
- **禁止** 将 `frontend/public/skins/fatfish` meme PNG 拓印为商用纹理  
- 网格 / clip / morph 名尽量对齐 `manifest.ts`；缺项时引擎降级 tint / 整模可点  
- 大文件走 Git LFS（仓库根 `.gitattributes`）  

外发规格：[`docs/zh/brief-fatfish-3d/v1`](../../../../docs/zh/brief-fatfish-3d/v1/index.md)。
