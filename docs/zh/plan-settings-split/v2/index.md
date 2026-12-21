# plan-settings-split v2 — Skill 右栏去掉二级 tab

| 文档信息 | 内容 |
|---|---|
| 版本 | **v2** |
| 日期 | 2026-12-21 |
| 状态 | **草案**（待确认后实施） |
| 前序 | [`v1`](../v1/index.md)（双栏 L2 + 右栏 L3；已实施） |
| 线框 | [`design/settings-skill-nav-wireframe.html`](../../../../design/settings-skill-nav-wireframe.html) |
| 一句话 | 左栏仍是一项「Skill」。右栏不再「标题 Skill + 下面一排 tab」；「已入库 / 目录 / 待处理」升到页头，作为这一页的一级 tab |

2026-12-21 修订：上一稿把三项拆进左栏。按反馈收回，左栏不动，只改右栏结构。

---

## 0. 结论（待拍板）

1. **左栏不动**。仍是一项「Skill」，`settingsHref("skill")` 默认 `tab=installed`。窄屏顶栏 chips 仍按分区，一项「Skill」。
2. **只改 Skill 右栏页头**。删掉 `h2`「Skill」。三个 tab 升到页头位置，选中项用现有页头标题字号（20px / 650）。下面直接是当前 pane。
3. **其它分区不动**。MCP、模型、人格等仍是「分区标题 + 右栏 L3」。
4. **URL 不变**：`/settings?section=skill&tab=installed|catalog|inbox`。`catalog=1`、`highlight=`、旧 `section=agent&tab=skill` 兼容。
5. **目录筛选保留**：`全部 / 未安装 / 已装 / 已启用` 留在「目录」内容里，不是第二排 tab。
6. **能力实现不动**：安装、启用、提取、预览、添加弹窗不改。

未确认前不改产品代码。

---

## 1. 现状

```text
左栏：Skill
右栏：
  Skill                         ← h2，与左栏重复
  了解这个分区
  已入库 | 目录 | 待处理        ← 13px 底边 tab，读成二级
  （当前 pane）
```

目录 pane 里 `MarketSection` 再写一次「Skill 目录」，和页头、tab 叠成三层。

| 层 | 实现 |
|---|---|
| 左栏 | `SettingsNavRail`，一项 `Skill` |
| 页头 | `SettingsWorkspace`：`h2` = `section.label`，其下 `SettingsL3Tabs` |
| 内容 | `SkillTab`：`catalog` → `MarketSection`；`installed` / `inbox` → `SkillSection` 的 `pane` |

---

## 2. 目标结构

### 2.1 左栏

与 v1 相同，不增项、不改文案、不改分组。

```text
智能
  模型
  Skill
  MCP
```

### 2.2 右栏页头

```text
已入库     目录     待处理          ← 唯一 tab 行，顶到页头
了解这个分区                        ← 跟当前 tab 的说明
（当前 pane，不再出现第二排 tab）
```

| | 改前 | 改后 |
|---|---|---|
| 页头标题 | 固定「Skill」 | 不渲染。选中 tab 承担标题 |
| tab 位置 | 标题下方，13px | 页头槽位；选中 20px/650，未选 15px/muted |
| tab 数量 | 3 | 3，文案不变 |
| 底边指示 | 有 | 保留，跟选中项 |
| 分区入场动画 | 换 L3 不播 | 仍不播（还是同一个 `section=skill`） |

选中 / 未选都左对齐到现有页头内边距（22px）。`aria-label="Skill"` 标在 tablist 上，补上拿掉的标题名。

三页说明（点「了解这个分区」才展开，默认仍收起）：

| tab | blurb |
|---|---|
| 已入库 | 已装技能。启用后，云端对话只注入名称与简介。 |
| 目录 | 发现并安装策展 Skill。安装后默认停用。 |
| 待处理 | 自动提取与待审阅草稿。预览后再启用。 |

### 2.3 三个 pane

**已入库**

```text
已入库     目录     待处理
了解这个分区

                              [＋ 添加技能]
Weekly Report                 [预览] [停用]
Meeting Notes                 [预览] [启用]
已启用 N 个 · 云端对话只注入名称与简介…
```

空态沿用现文案。卡内不再写「已入库技能」小标题。

**目录**

```text
已入库     目录     待处理
了解这个分区

[搜索 Skill…]                         [刷新目录]
[全部 | 未安装 | 已装 | 已启用]
数据源：种子 · 发版内置
Skill  Frontend Design                      [安装]
Skill  Doc Co-authoring                     [安装]
```

卡内「Skill 目录」大标题和那段说明收掉（页头 tab 与 blurb 已承担）。筛选 Segmented 保留。

**待处理**

```text
已入库     目录     待处理
了解这个分区

自动提取              [从历史提取] [开启自动]
待提取候选 …                          [抽成草稿]
待审阅草稿 …                          [预览] [丢弃]
```

空态：「暂无待处理项。可开启自动提取，或从历史扫描。」

### 2.4 窄屏

顶栏 chips 仍是分区（含一个「Skill」）。右栏页头仍是这三枚一级 tab，不再在标题下再排一排。

### 2.5 从目录去管理

```text
目录里点「启用」或「去管理」
  → /settings?section=skill&tab=installed&highlight=<id>
  → 页头选中「已入库」，对应行高亮并滚入视野
```

左栏始终停在「Skill」。

---

## 3. 线框

可切换对照见 [`design/settings-skill-nav-wireframe.html`](../../../../design/settings-skill-nav-wireframe.html)。静态对照：

```text
改前
┌────────┬──────────────────────────────────────────┐
│ [Skill]│ Skill                                    │
│  MCP   │ 了解这个分区                              │
│        │ 已入库   目录   待处理                    │
│        │ Skill 目录                               │
│        │ [搜索…]              [刷新目录]          │
│        │ [全部|未安装|已装|已启用]                │
└────────┴──────────────────────────────────────────┘

改后
┌────────┬──────────────────────────────────────────┐
│ [Skill]│ 已入库    目录    待处理                 │
│  MCP   │ 了解这个分区                              │
│        │ [搜索…]              [刷新目录]          │
│        │ [全部|未安装|已装|已启用]                │
└────────┴──────────────────────────────────────────┘
```

左栏两项都是同一个「Skill」。

---

## 4. 实现要点

不新增依赖，不改 Rust，不改 `SettingsNavRail` 的数据源。

| 文件 | 改动 |
|---|---|
| `SettingsWorkspace` | `section.id === "skill"` 时不渲染 `h2`。`SettingsL3Tabs` 使用页头字号变体（选中对齐 `settingsMainTitle`） |
| `SettingsL3Tabs` / `chromeClasses` | 增加页头变体 class，只给 Skill 用。底边 ink 计算保持 |
| `settingsSections.ts` | `skill.blurb` 改成按 tab 取说明；或在 tab 上加可选 `blurb`。左栏 label 仍是「Skill」 |
| `SettingsSectionView` `SkillTab` | pane 挂载不变 |
| `MarketSection` | `kindFilter="skill"` 且 `embedInPane` 时不渲染卡内标题与说明 |
| `SkillSection` | `pane="installed"` 时列表不再加「已入库技能」小标题 |

`settingsHref` / `resolveSettingsLocation` / `settingsCapabilityHref` 返回值不变。

切换 Skill 三个 tab 时 `sectionId` 不变，`animatePane` 维持关闭。

### 明确不改

- 左栏、窄屏 chips 的项列表
- MCP 与其它分区的「标题 + L3」
- 目录筛选、搜索、刷新、安装状态
- `CapabilitySection.tsx`（无引用，本期不删）

`MarketSection.tsx` 若只加隐藏标题的条件，改后仍须 ≤700 行。

---

## 5. 测试

| 文件 | 补什么 |
|---|---|
| `frontend/tests/settingsSections.test.ts` | 现有 href / `catalog=1` 期望保持；左栏分组仍含单个 `skill` |
| `frontend/tests/SettingsWorkspace.test.tsx` | Skill 目录：左栏只有 `settings-nav-skill`；页头 tablist 含三项；没有 heading「Skill」；选中项为「目录」。形象页仍是标题 + L3，防止误伤 |
| Market / Skill 测试 | 目录嵌入时不再出现卡内标题「Skill 目录」 |

质量门：`cd frontend && npx tsc --noEmit`；`npm run test`；改到的组件 `npm run lint`。

---

## 6. 里程碑

| | 内容 |
|---|---|
| **M0** | 本文档 + 线框 |
| **M1** | Skill 右栏页头：tab 上提，去掉 h2 |
| **M2** | 目录卡内标题去重；三页 blurb |
| **M3** | 单测与质量门 |

---

## 7. 非目标

- 不把 Skill 拆成左栏三项
- 不上提 MCP 或其它分区的 L3
- 不把「全部 / 未安装 / 已装 / 已启用」改成 tab
- 不改装≠启、Ask、深链形状
- 不做待处理角标、设置内搜索

---

## 8. 验收

- [ ] 左栏「智能」仍是「模型 / Skill / MCP」，没有「Skill 目录」这类新项
- [ ] 进入 Skill 后，右栏顶部是「已入库 / 目录 / 待处理」，上面没有「Skill」标题
- [ ] 三页都只有这一排 tab
- [ ] 目录页仍有搜索和安装状态筛选，且没有第二块「Skill 目录」大标题
- [ ] `section=skill&tab=catalog`、`catalog=1`、`highlight` 仍落到正确页
- [ ] 形象、MCP 等页仍是「分区标题 + 原 L3」
- [ ] 前端 typecheck / test / lint 通过

---

## 9. 变更记录

| 日期 | 说明 |
|---|---|
| 2026-12-21 | 初稿曾把三项拆进左栏 |
| 2026-12-21 | 修订：左栏保持一项 Skill；三项升为右栏页头一级 tab |
