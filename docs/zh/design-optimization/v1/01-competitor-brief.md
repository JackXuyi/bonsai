# bonsai 竞品情报简报（团队共享 · 主理人调研整理 2026-12-12）

## 当前产品现状（设计优化基线）

- **产品**：bonsai（盆栽），桌面 AI 伙伴，本地优先记忆 + 有脾气的人格 + 桌面宠物形态 + 开源。
- **定位**：介于「AI 陪伴」与「AI 助手」之间；反谄媚靠机制；成长绑理解准确度，不绑互动时长；不做恋爱伴侣/角色商店/无限时长。
- **窗口**：520×560 桌面小窗；左侧 tab 导航（对话 / 表情 / 工具 / 记忆 / 设置）+ 右侧内容；页头显示状态（本地·模型名）。
- **视觉 token**（design/ui-mockup.html）：暖米色纸感背景 #f4f1e9 / #e7e1d1，卡片 #fffdf8，盆栽绿 #4c8c2b（accent），陶土棕 #8b5a2b，墨色 #322f20；细线边框 #e3ddcb；轻阴影；系统字体栈；圆角 8–12px。
- **表情脸**：SVG 盆栽拟人（花盆 + 树干 + 叶冠 + 眼睛 + 嘴），左上小脸可点击打招呼；形态分破土/抽枝/成形/成景/休眠。
- **能力**：本地/云端双模型 tab、模型卡片切换、下载模拟、云端 opt-in 警示、记忆分类徽章、事件/事实列表、预测卡、审批卡、工具调用记录等。

## 竞品四路线对标

| 路线 | 代表产品 | 视觉语言 | 核心交互范式 | 对 bonsai 可借鉴 |
|---|---|---|---|---|
| ① AI 桌面伴侣（有形象能对话） | Animama、xiaoke.ai、N.E.K.O.、Coopanion、GeminiPet、Project AIRI、Local Waifu、Soul of Waifu | 3D/Live2D 形象、表情驱动 | 形象为主体，聊天浮层附属 | 结构化情绪输出驱动表情；记忆文件系统可编辑 |
| ② 桌面宠物组件（轻量低打扰） | StellarPet、dsh-pet、Desktop Pet(HOP)、LUMI、Desktop Mate、Bongo Cat | 像素/2D 精灵/小形象 + 气泡 | 单击摸、拖拽抛掷、贴边、托盘找回 | 低打扰原则、6 语义动作集、物理手感 |
| ③ 本地优先 AI 助手（记忆是核心价值） | Bitterbot、CC Companion、OpenMousebot、Screenpipe、Pieces、Cherry Studio、LM Studio、Jan | 工具化、无/弱形象 | 记忆面板 / 知识图谱 / 时间线 | 记忆分层架构与可审计呈现；人格文件与记忆文件分离 |
| ④ AI 记忆 App | Rewind/Limitless、Mem0、Mem.ai、Supermemory | 时间线 / 搜索框 | 「问过去」式检索 | 记忆可视化（星座/时间线）、隐私控制粒度 |

## 竞品视觉参考（截图）

> 本章为四路线对标的视觉佐证，按路线分组。截图均来自公开网络搜索，仅作设计参考，版权归原作者所有。图片存放于 `assets/`，可直接在此文档预览。
> 对照现状：bonsai 是 **520×560 小窗**，下图竞品多为 1000px+ 桌面大窗，借鉴时关注**信息架构与状态表达**，不必照搬密度。

### 路线① AI 桌面伴侣（有形象能对话）

**Local Waifu — 三栏结构：会话列表 / 对话流 / 角色面板**
![Local Waifu 三栏界面](assets/local-waifu-companion.png)

- 来源：itch.io《Local Waifu》产品页（https://waifuchan.itch.io/local-waifu）
- 可借鉴：左侧多会话、中间对话流、右侧角色属性面板的**三栏分层**；对应洞察 [I8] 的 Memory Book / 关系等级可视化。bonsai 小窗应把角色面板收进「它」页，不做常驻三栏。

**Live2D 桌宠（ChatWaifu / Steam）— 形象悬浮 + 深色聊天浮层**
![Live2D 桌宠与聊天窗](assets/live2d-desktop-companion.jpg)

- 来源：Steam《AI萌娘 / ChatWaifu》商店页（https://store.steampowered.com/app/2331610/ChatWaifu）
- 可借鉴：角色独立于对话窗悬浮、气泡贴角色显示；对应洞察 [I1][I2][I11]。验证 Phase 1「表演态/陪伴态双模式」与「气泡贴边内收」的必要性。深色高饱和是 bonsai 需**刻意避开**的方向。

### 路线② 桌面宠物组件（轻量低打扰）

**dsh-pet — 设置页 IA：分类标题 → 设置卡片 → 设置项，气泡动作开关**
![dsh-pet 设置页](assets/dsh-pet-settings.jpg)

- 来源：东坡下载《dsh桌宠》（https://www.uzzf.com/ydapp/813138.html）
- 可借鉴：直接对应洞察 [I4]——设置项单一归属、固定层级、依赖渐进显示、状态胶囊。bonsai 设置 15 分区可参照此结构收敛；截图中的气泡/动作开关可复用于「低打扰」开关组。

### 路线③ 本地优先 AI 助手（记忆是核心价值）

**Jan — 深色单窗三栏：会话列表 / 对话 / 线程设置（模型与参数）**
![Jan 本地 LLM 界面](assets/jan-local-llm-ui.webp)

- 来源：AI Market Cap《Jan.ai》/ CSDN 本地部署指南（https://blog.csdn.net/gitblog_00886/article/details/152055047）
- 可借鉴：右侧「线程设置」抽屉承载模型选择 + 推理参数（temperature / max tokens），**按需展开不占常驻空间**；正是 bonsai 520×560 小窗需要的密度控制范式。对应洞察 [I10]。

**Jan — 离线模式 + GDPR 合规的三点承诺**
![Jan 离线隐私说明](assets/jan-offline-gdpr.webp)

- 来源：Meet AI Tools《GDPR Compliant AI Tool 2026》（https://meetaitools.com/gdpr-compliant-ai-tool-free-2026）
- 可借鉴：「100% Offline / No Data Leaves / Full Privacy」三点式承诺 + 左下角 **Offline Mode 常驻标识**——直接支撑 Phase 1/2 的 `PrivacyChip` 设计（绿=本机可信），是「本地优先=可验证承诺」的现成范式。

**Cherry Studio — 工具化工作台：左侧功能栏 + 助手网格 + 对话区**
![Cherry Studio 工作台](assets/cherry-studio-workstation.png)

- 来源：Cherry Studio 官网（https://www.cherry-software.com/）经 MWM / 奕昇AI 转引
- 可借鉴：助手/能力以**卡片网格**集中入口 + 左侧稳定功能栏；对应洞察 [I10] 三档授权与 Marketplace 集中入口。bonsai 工具不单列导航，可借鉴其「能力卡片」语义而非布局。

**LM Studio — 浅色对话界面：极简单栏 + 底部模型状态条**
![LM Studio 对话界面](assets/lm-studio-chat.png)

- 来源：《2026 国产 AI 工具清单》GitCode（https://gitcode.csdn.net/69cf6e6854b52172bc66aff7.html）
- 可借鉴：底部常驻模型/状态条（当前模型、速率、上下文）——轻量状态表达方式，比弹窗更低打扰。

**LM Studio — 深色对话界面**
![LM Studio 深色界面](assets/lm-studio-dark.png)

- 来源：Lossless《LM Studio》（https://www.lossless.group/toolkit/ai-toolkit/ai-interfaces/ai-workspaces/lm-studio）
- 可借鉴：深色主题下用**极窄侧栏 + 大留白**保持可读；为 Phase 1 新增暖调 `moss-ink` 深色主题提供对照（bonsai 应用暖墨绿而非冷灰蓝）。

### 路线④ AI 记忆 App

**Rewind — 时间线搜索：「问过去」式检索 + 卡片瀑布**
![Rewind 记忆时间线](assets/rewind-memory-timeline.png)

- 来源：LDDGO《人工智能时代前端如何抓住机会》转引（https://lddgo.net/article/url/q9yj）
- 可借鉴：顶栏搜索 + 时间线 + 内容卡片；对应洞察记忆可视化。bonsai 的 `/memory` 真实页可采用「搜索 + 事实/事件卡片流」，但需保持小窗单列，不做多列瀑布。

### 截图对照小结

| 观察 | 证据截图 | 对 bonsai 的结论 |
|---|---|---|
| 隐私承诺被做成**可见标识**而非隐藏设置 | Jan 离线页、Local Waifu | 坐实 `PrivacyChip` 常驻设计，本地/云端状态必须一眼可辨 |
| 配置与参数走**按需抽屉/侧栏**，不占常驻空间 | Jan 三栏、LM Studio 窄栏 | 支持 Phase 2 方案 A：不建常驻功能侧栏，设置收进抽屉 |
| 桌宠形象走**高表现力 3D/Live2D** 路线 | Live2D 桌宠、Local Waifu | bonsai 靠「结构化情绪 + 参数化脸」做轻量差异，避开重资产 3D |
| 记忆普遍是**一等入口** | Local Waifu、Rewind | 坐实记忆从设置 15 分区提升为一级导航 |
| 深色竞品多为冷灰蓝 | LM Studio 深色、Jan | bonsai 深色主题应做**暖墨绿**以守住品牌语言 |

## 关键设计洞察（按可借鉴价值排序）

1. **Animama（AGPL）**：人格 = 可编辑 `IDENTITY.md`；记忆 = 可读写 Markdown 文件系统 + 版本回滚；24 情绪（Plutchik 8 对极性）/ 300+ 手势；**每次回复 = 文本 + 情绪 + 手势的结构化三元组**，表情是输出 schema 一等字段而非事后映射。已知硬伤：本地模型难稳定输出严格 JSON。
2. **xiaoke.ai（Apache 2.0）**：「3D 表演舞台 / 透明桌宠」双模式共用一套形象；LLM 流式内嵌 `[emo:][act:][dance:][cam:]` 标签；角色日志叙事化记忆；「我们的空间」场景化记忆；Picture 页实时预览调光。
3. **GeminiPet · 星汐（Go+Wails）**：单一主窗口六视图（对话空间/表情包/人格与心情/记忆档案/自主与日记/设置）——**IA 骨架直接参照**：人格、记忆各自独立成一等导航项；六维昼夜情绪 + 24h 作息；真人拆条发送 + 沉默权；中文输入法组合态防误触。
4. **dsh-pet**：设置页 IA 公开重组文档——每设置项单一归属；一级侧栏只放稳定互斥任务域；固定层级「页面标题→分类标题→设置卡片→设置项」；依赖项渐进显示/禁用；隐藏项时重算分隔线；六档 Agent 状态动画 + 头顶一句话汇报；右键睡觉静音。
5. **StellarPet**：资源纪律（角色包动画缓存 2–3MB，托盘暂停）；**忙碌时提醒延后而非弹出**；**拖拽时气泡自动贴边内收**；6 语义动作 + 状态胶囊。
6. **Desktop Pet(Cognia, Tauri+Next.js)**：三窗口角色 main/overlay/popup（popup 独立窗口避免 resize 竞态）；`/pet` 响应式 master-detail 分组侧栏（Nurture/Chat/Shop/Customize/Characters/Insights/Journal/Dex/Achievements）；入口收敛到单一 `openDesktopPetWindow()`；自定义工作区唯一所有权；三皮肤渲染器。
7. **Bitterbot**：人格 = GENOME(不可变)+Phenotype(演化)双层；四文件工作区（GENOME/MEMORY/PROTOCOLS/TOOLS）；8 响应维度；置信度贝叶斯更新；Dream Engine 7 模式重写工作记忆。
8. **Local Waifu（2026-11）**：12 步人格向导（Big Five/依附类型）；Memory Book 每条可溯源可编辑可删除 + Memory map 关系图 + Growth 看板；7 级关系 + 13 情绪 + 10 自适应旋钮；本地失效不偷走云端；主动功能全默认关。
9. **Coopanion**：气泡引导 onboarding；触摸手势分级（戳/摸头/抛掷搬家）；活动气泡用动画图标表状态；**权限四档渐进授权**；API Key/记忆/对话全留本机。
10. **Cherry Studio**：Agent 动手前询问三档（始终/本次/拒绝）；工具步骤默认展开、同类折叠；Marketplace 集中入口；通知抽屉带未读标记。
11. **AI Desktop Pet(Steam) / LUMI / Alife**：本地 LLM + VRM/Live2D + 长期记忆 + 场景感知的成熟形态；LUMI 深色简约对话框 + 手绘动画 + 专注模式/全屏自动隐藏。

## 伦理与风险边界（须写入设计原则）

- 不用饥饿/死亡/连续签到惩罚制造留存；离开几天回来仍友好回应（Desktop Pet 规划）。
- 本地优先 = 可验证承诺：数据不出机、可导出、可删除；本地引擎失效不偷走云端（Local Waifu / Rewind 教训）。
- 「本地优先」与「表情表现力」有工程张力：可用 grammar-based 受限解码或小模型情绪分类器化解，不要求主模型输出严格 JSON。
- 人格内容与引擎解耦，避免引擎与作者 canon 深度耦合（ackem 反面案例）。

## 主理人给各阶段的约束

- 尊重 bonsai 既有「暖米色纸感 + 盆栽绿」品牌语言，在其上做现代化增强，不强行套用其他项目的 indigo purple。
- 遵循项目 AGENTS.md：组件图标优先 + aria-label、Tailwind 样式、zustand 跨组件状态、单文件 ≤700 行、MUST 质量门。
- 用户偏好：极简细线、毛玻璃卡片、渐变、简约风减少视觉冗余；结构化输出（对比表/分类汇总/优先级）。
- 交付物：结构化 Markdown 方案文档（docs 版本化目录）+ 可视化的优化设计稿 HTML。
