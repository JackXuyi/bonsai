# plan-settings-split v3 — Skill 右栏五枚 tab 与搜索

| 文档信息 | 内容 |
|---|---|
| 版本 | **v3** |
| 日期 | 2026-12-21 |
| 状态 | **已实施**（前端 IA；左栏不动） |
| 前序 | [`v2`](../v2/index.md)（右栏页头三 tab；未实施）；[`v1`](../v1/index.md)（双栏 L2 + 右栏 L3；已实施） |
| 线框 | [`design/settings-skill-tabs-wireframe.html`](../../../../design/settings-skill-tabs-wireframe.html) |
| 一句话 | 左栏仍是一项「Skill」。右栏去掉「目录」，页头改为「全部 / 已启用 / 已安装 / skills 市场 / 待处理」，并带搜索 |

---

## 0. 结论（待拍板）

1. **左栏不动**。仍是一项「Skill」。窄屏 chips 仍按分区。
2. **右栏只留一排 tab**，文案固定为：`全部` · `已启用` · `已安装` · `skills 市场` · `待处理`。不再出现「目录」「已入库」。
3. **搜索**过滤当前 tab 的列表。宽屏放在 tab 行右侧；窄屏放在 tab 模块上方。
4. **默认 tab** 为「全部」。未带 tab 的 Skill 入口落到「全部」。`tab=installed` 表示「已安装」。旧 `tab=catalog` 与 `catalog=1` 落到「skills 市场」。
5. **目录里原来的状态筛选拿掉**（全部 / 未安装 / 已装 / 已启用），改由页头 tab 承担。
6. **安装、启用、提取、预览、添加** 的行为不变。待审阅草稿只出现在「待处理」。

已按本节实施。`tab=installed` 现表示「已安装」；未带 tab 的 Skill 入口落到「全部」。

---

## 1. 和上一稿的差别

v2 把「已入库 / 目录 / 待处理」升到右栏页头。本版按新反馈改 tab 集合：

| v2 | v3 |
|---|---|
| 已入库 | 拆成「全部」「已启用」「已安装」 |
| 目录 | 改名为「skills 市场」，只列尚未安装的策展 Skill |
| 待处理 | 保留 |
| 目录内 Segmented 筛选 | 删除 |
| 搜索只在目录 | 五个 tab 都可搜当前列表 |

左栏、MCP、其它分区的「标题 + L3」仍不动。

---

## 2. 右栏结构

```text
左栏 [Skill]

宽屏
  全部   已启用   已安装   skills 市场   待处理          [搜索 Skill…]
  了解这个分区
  （当前 tab 的列表）

窄屏
  [搜索 Skill…]
  全部  已启用  已安装  skills 市场  待处理
  了解这个分区
  （当前 tab 的列表）
```

页头不再写「Skill」。五枚 tab 用 13px，选中加粗并保留底边指示。选中项不放大到 20px，否则和搜索挤在一行里放不下。

「了解这个分区」仍默认收起，说明跟当前 tab：

| tab | blurb |
|---|---|
| 全部 | 本机已装技能，含启用与停用。 |
| 已启用 | 已打开的技能。云端对话会注入名称与简介。 |
| 已安装 | 已装但未启用的技能，含拒载。 |
| skills 市场 | 策展目录里还没装的 Skill。安装后默认停用。 |
| 待处理 | 自动提取与待审阅草稿。预览后再启用。 |

---

## 3. 每个 tab 列什么

数据仍来自现有 `skillList`、`marketCatalog`、自动提取队列。不新增接口。

待审阅草稿（`autoExtracted && !enabled`）只进「待处理」，不进「全部 / 已安装」。

| tab | 列表 | 行内操作 |
|---|---|---|
| 全部 | 本机技能，不含待审阅草稿。含已启用、已停用、拒载 | 预览；启用或停用；删除。页内保留「＋ 添加技能」 |
| 已启用 | 上表中 `enabled === true` | 预览、停用、删除 |
| 已安装 | 上表中 `enabled === false`，含拒载 | 预览、启用、删除；拒载只显示原因 |
| skills 市场 | 策展目录中 `state === not_installed` 的 Skill | 安装。需要用户字段时仍走现有安装弹窗 |
| 待处理 | 自动提取开关、历史候选、待审阅草稿 | 与现在「待处理」相同 |

市场里已经装上的项，不在「skills 市场」重复出现；它们在「全部 / 已启用 / 已安装」。策展未收录的本机技能只出现在前三个 tab。

「skills 市场」保留「刷新目录」和数据源一行，放在列表上方、搜索下方。搜索框本身在页头，市场页不再单独放一个搜索框。

从市场安装成功后，该项离开市场列表。用户可切到「已安装」看到它（安装后默认停用）。

---

## 4. 搜索

| 项 | 约定 |
|---|---|
| 范围 | 只过滤当前 tab |
| 匹配 | 名称、简介、id；市场项另匹配 tags。待处理匹配任务目标、技能名、简介 |
| 空查询 | 显示该 tab 全量 |
| 无结果 | 「没有匹配的技能。」并提供「清除搜索」 |
| 切换 tab | 保留搜索词，按新 tab 重新过滤 |
| 占位 | `搜索 Skill…` |
| 位置 | 宽屏：tab 行右侧，与 tab 垂直居中。窄屏（≤719px）：搜索在 tab 行上方，全宽 |

搜索是页头控件，不做成第六枚 tab。

---

## 5. URL

| 入口 | 落地 |
|---|---|
| `/settings?section=skill` | `tab=all` |
| `tab=all` | 全部 |
| `tab=enabled` | 已启用 |
| `tab=installed` | 已安装 |
| `tab=market` | skills 市场 |
| `tab=inbox` | 待处理 |
| `tab=catalog` 或 `catalog=1` | skills 市场，并 replace 成 `tab=market` |
| `highlight=<id>` | 该技能已启用 → `tab=enabled`；已装未启用或拒载 → `tab=installed`；仍是草稿 → `tab=inbox`。行高亮并滚入视野 |

`settingsHref("skill")` 默认改为 `tab=all`。`settingsCapabilityHref("skill")` 同步。带 `catalog: true` 的调用改为 `tab=market`。

左栏点「Skill」进入「全部」。

---

## 6. 线框

可切换线框见 [`design/settings-skill-tabs-wireframe.html`](../../../../design/settings-skill-tabs-wireframe.html)。

```text
┌────────┬─────────────────────────────────────────────────────────┐
│ [Skill]│ 全部  已启用  已安装  skills 市场  待处理   [搜索 Skill…] │
│  MCP   │ 了解这个分区                                            │
│        │                                    [＋ 添加技能]        │
│        │ Weekly Report                         [预览] [停用]     │
│        │ Meeting Notes                         [预览] [启用]     │
└────────┴─────────────────────────────────────────────────────────┘
```

「skills 市场」把最后一列换成「安装」，并去掉「添加技能」。

---

## 7. 实现要点

| 文件 | 改动 |
|---|---|
| `settingsSections.ts` | `skill.tabs` 改为 `all / enabled / installed / market / inbox`。默认 tab `all`。`catalog` 解析到 `market` |
| `SettingsWorkspace` | Skill 不渲染 `h2`「Skill」。页头为五枚 tab + 搜索。搜索状态可放在页头，经 pane 过滤；或 pane 自己读同一查询。优先页头持有查询，避免五个 pane 各做一套 |
| `SettingsSectionView` `SkillTab` | 按新 tab 挂列表。市场只挂未安装项 |
| `SkillSection` | 增加按启用状态过滤；列表支持外部搜索词。添加按钮留在全部 / 已安装 |
| `MarketSection` | Skill 嵌入时隐藏卡内标题、自带搜索、状态 Segmented；只渲染未安装项。MCP 目录页保持原样 |
| 测试 | 更新 `settingsSections` 默认 tab、`catalog=1` 映射；Workspace 断言五枚 tab、无「目录」、有搜索框 |

`MarketSection.tsx` 当前约 594 行，改动后须仍 ≤700。超出则把 Skill 市场列表拆到同目录新文件，不把 MCP 逻辑一起搬。

切换 tab 仍属同一 `section=skill`，不播分区入场动画。

---

## 8. 非目标

- 不改左栏
- 不改 MCP 的「本机 / 目录 / 日志」
- 不把搜索做成跨 tab 的全局结果页
- 不改安装默认停用、Ask、预览后再启用
- 不做待处理角标

---

## 9. 验收

- [ ] 左栏仍只有一项「Skill」
- [ ] 右栏 tab 为「全部、已启用、已安装、skills 市场、待处理」，没有「目录」
- [ ] 宽屏搜索在 tab 右侧；窄屏搜索在 tab 上方
- [ ] 搜索只缩小当前 tab 的列表
- [ ] 「已启用」「已安装」互不重复；草稿只在「待处理」
- [ ] 「skills 市场」只出现未安装的策展 Skill，可安装
- [ ] 旧 `tab=catalog`、`catalog=1` 进入 skills 市场
- [ ] 前端 typecheck / test / lint 通过

---

## 10. 变更记录

| 日期 | 说明 |
|---|---|
| 2026-12-21 | v3：去掉「目录」；五枚 tab；搜索在 tab 右侧或上方 |
