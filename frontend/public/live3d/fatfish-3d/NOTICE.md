# fatfish-3d — 许可与来源

本目录用于 **定制大肥鱼** glTF/GLB（`model.glb`）。

| 组件 | 许可 |
|---|---|
| Three.js 引擎 | MIT（见 frontend 依赖） |
| 程序化占位网格（无 GLB 时） | 本仓库自有几何；**不是**品牌终态 |
| `model.glb`（定制角色） | **定制合同**；入库时在下表补全 |

## 定制合同摘要（入库时填写）

| 项 | 内容 |
|---|---|
| 甲方 / 工作室 | _待填_ |
| 交付日 | _待填_ |
| 桌面客户端分发权 | _待填（local-first 桌面应用内嵌）_ |
| 改参 / 再导出范围 | _待填_ |
| 包体约 | _待填 MB_ |

## 硬约束

- **未放入正式 GLB 前**：运行时使用程序化占位；Bake 亦同  
- **禁止** Cubism / Live2D Core；**禁止** 任意远程 URL 拉模型  
- **禁止** 将 `frontend/public/skins/fatfish` meme PNG 拓印为商用纹理（personal 皮仅作造型参考）  
- 网格 / clip / morph 名对齐 `frontend/src/components/face/model3d/manifest.ts`  
- 大文件走 Git LFS（仓库根 `.gitattributes`）；PR 写包体增量  

外发规格全文：[`docs/zh/brief-fatfish-3d/v1`](../../../../docs/zh/brief-fatfish-3d/v1/index.md)。
