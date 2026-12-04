# 外发建模 brief：大肥鱼 3D（fatfish-3d）

| 文档信息 | 内容 |
|---|---|
| 版本 | v1 |
| 日期 | 2026-12-04 |
| 用途 | 定制外包 / 自研交付对照；产品权威见 [`plan-persona-3d/v3`](../../plan-persona-3d/v3/index.md) §0.1 |
| 落盘 | 交付物放入 `frontend/public/live3d/fatfish-3d/model.glb` + 更新同目录 `NOTICE.md` |

## 1. 角色

- **名称**：大肥鱼（产品皮肤 id `fatfish` / 3D id `fatfish-3d`）
- **类型**：Q 版（chibi）**鲸系女仆少女**；非写实、非纯鱼体、非抽象几何
- **主题色**：深蓝 / 青蓝发 + 白荷叶边 + 少量金线；冷色干净
- **气质**：陪伴、偶发呆萌/疲惫/得意；calm 可「偷看」注视
- **参考皮**：`frontend/public/skins/fatfish/*.png`（仅造型参考；**禁止**把 meme 位图当商用纹理拓印）

## 2. 必保外形

| 要素 | 要求 |
|---|---|
| 比例 | 大头小身；全身可转；证件照裁胸上 |
| 发型 | 蓬松波浪蓝发；可有 ahoge |
| 眼 | 大亮蓝瞳 + 高光；七态变化大 |
| 腮红 | 浅粉常驻 |
| 耳鳍 | 头侧水平鲸鳍（识别关键） |
| 头饰 | 白荷叶女仆发箍 + 小蓝结 |
| 服装 | 深蓝女仆装、白围裙、白领结 |
| 鲸尾 | 身后粗尾上翘（识别关键） |
| 手 | 短圆 Q 手；可 poke/pat |

## 3. 七态（须可读差异）

| FaceState | 演出要点 |
|---|---|
| calm | 略侧/偷看感；眼看镜头 |
| focused | 疲惫或死鱼眼 |
| sleepy | 眯/闭眼；头微垂 |
| greeted | 睁眼亮；点头或轻抬手 |
| displeased | 眉眼下压 |
| thinking | 托腮或歪头 |
| proud | 挺胸 / 得意眼 |

禁止七态只靠换一个主色 tint。

## 4. 技术规格

| 项 | 规格 |
|---|---|
| 格式 | 单文件 `.glb`，嵌入纹理；**禁止** moc3 / Cubism |
| 面数 | 建议全身 8k–25k tris |
| 骨架 | 至少 `Root` → `Spine` → `Head`；可选 `Tail`、`EarL/R` |
| Hit 网格名 | `HitHead` / `HitFace` / `HitBody`（与 `manifest.ts` 一致） |
| Clips | 必：`idle`、`poke`、`pat`；建议：`greet`、`think`、`reset_pose` |
| Morph | 覆盖上表七态；小尺寸（44px）剪影仍可辨 |
| 材质 | 固有色清晰；偏哑光；少脏高光 |
| 包体 | 目标 ≤ 5–8 MB；仓库走 Git LFS（见根目录 `.gitattributes`） |

清单权威：`frontend/src/components/face/model3d/manifest.ts`。

## 5. 验收闸门（入库）

1. 不看标签能认出「大肥鱼」，与 PNG 品牌皮同一角色  
2. Live 舞台拖转 / hit / lookAt / 双击回正可用  
3. 七态 morph 或等价 clip 可辨  
4. Bake 头像与 Live 同一资产源  
5. `NOTICE.md` 填定制合同摘要（甲方、交付日、桌面分发权）  
6. PR 说明包体增量与 LFS  
