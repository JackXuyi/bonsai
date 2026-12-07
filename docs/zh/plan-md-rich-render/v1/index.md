# 方案：Markdown 富渲染（图表 / 思维导图 / 公式 / 代码高亮）

| 文档信息 | 内容 |
|---|---|
| 版本 | v1 |
| 日期 | 2026-12-07 |
| 状态 | **历史**（被 [`v2`](../v2/index.md) 取代；v2 补远程/本地图与 HTML 预览） |
| 上游 | [`plan-artifact-preview/v1`](../../plan-artifact-preview/v1/index.md)（产物预览复用 `MarkdownText`）；[`plan-chat-first-ui/v3`](../../plan-chat-first-ui/v3/index.md) |
| 定位约束 | 渲染全在前端；Rust 只改环境段一句格式声明（M3）；不放宽 CSP；不开 raw HTML；本地 / 云端模型同一套渲染 |
| 一句话 | **模型输出里的 ```` ```mermaid ```` 图表、```` ```markmap ```` 思维导图、公式、代码块在气泡、产物预览、skill 预览三处统一渲染；渲染失败退回源码，不白屏。** |

---

## 0. 现状

唯一渲染入口 `frontend/src/components/chat/MarkdownText.tsx`：`react-markdown@10` + `remark-gfm@4`，排版靠 `bubbleClasses.chatMdProse`。三个调用方：

| 调用方 | 场景 |
|---|---|
| `MessageBubble.tsx` | 对话气泡（流式） |
| `ArtifactPreview.tsx` | 产物 `.md` 只读预览 |
| `SkillPreviewDialog.tsx` | skill 正文 / 引用文件预览 |

已具备：段落、标题、粗斜体、列表、引用、行内代码、代码块（无高亮）、链接、分隔线、GFM 表格 / 删除线 / 任务列表 / 自动链接 / 脚注。raw HTML 默认不渲染（保持）。

---

## 1. 竞品能力对照

资料来源：Cursor 官方论坛工作人员答复（2026-07～09）；WorkBuddy / CodeBuddy 官方文档与更新记录（2026-11）。「—」表示未见公开说明，不等于确认不支持。

| 能力 | Cursor（对话） | WorkBuddy（对话 + Markdown 预览） | bonsai 现状 |
|---|---|---|---|
| GFM 基础（表格 / 任务列表 / 删除线） | 支持 | 支持 | **支持** |
| 代码块语法高亮 + 语言标签 | 支持 | 支持（可切换语言） | **缺** |
| 代码块一键复制 | 支持 | 支持 | **缺**（只有整条消息复制） |
| Mermaid 图表 | 支持 flowchart / sequence / class / state / ER / xychart；timeline、pie、gantt、**mindmap**、gitGraph、journey、C4 **不支持**（会误报语法错误） | 支持；代码 / 图形切换、放大、全屏、导出图片、暗色主题适配 | **缺** |
| 思维导图 | 不支持（mermaid mindmap 不在白名单） | Markdown 内嵌未见说明；文件浏览器可开 `.xmind` | **缺** |
| 数学公式 | 块级 `$$…$$` / `\[…\]`；行内 `\(…\)`；单 `$` **故意禁用**（与金额冲突） | 支持 LaTeX；修过「代码块里 `\[` 被误渲染成公式」 | **缺** |
| 流式输出时的半截语法容错 | 支持 | 修过「流式 Markdown 标记异常」 | 部分（react-markdown 每次全量重解析，半截围栏会闪成代码块） |
| Markdown 图片 | 支持 | 支持（全屏 / 下载） | 受 CSP 限制：只认 `asset:` / `blob:` / `data:`，远程图裂图 |
| HTML 预览 | — | 支持（独立页签 / 缩放） | 不做（产物预览非目标） |
| 所见即所得编辑 | 原生 md 编辑器 | 支持（划词菜单、悬浮块菜单） | 不做（只读） |

---

## 2. 缺口与取舍

| 缺口 | 本方案 | 理由 |
|---|---|---|
| Mermaid 图表 | **做**（M1） | 用户诉求核心；「讲清楚流程」类回答收益最大 |
| 思维导图 | **做**（M1，用 markmap） | 两家对话里都没做好，是超车点；markmap 直接吃 Markdown 列表、可折叠，模型最容易写对 |
| 数学公式 | **做**（M2） | 学习 / 理财类问答常见；依赖轻 |
| 代码高亮 + 复制 | **做**（M2） | 代码块是高频内容，现在是灰底纯文本 |
| 流式容错 | **做**（随 M1） | 图表在流式中途渲染会反复报错闪烁 |
| 远程图片 | **不做** | Local-first：加载远程图会把 IP / 时间泄露给第三方（AGENTS §2）；保持裂图改为显示「图片链接」文本即可，另议 |
| 本地图片 / HTML 预览 / 编辑器 | **不做** | 需放宽 asset scope 或越出只读定位，另立方案 |
| 图表导出 PNG/SVG 到磁盘 | **不做**（M1 只做复制源码） | 写盘要走 Rust command + 保存对话框，单独立项 |

---

## 3. 设计

### 3.1 依赖（需裁决，AGENTS §6 / §9）

| 包 | 用途 | 体积 / 加载 | 许可证 |
|---|---|---|---|
| `mermaid@^11` | 流程图、时序图、甘特、timeline 等 | 大（MB 级）→ **仅在出现 mermaid 块时 `import()` 懒加载**，首屏零成本 | MIT |
| `markmap-lib` + `markmap-view`（d3） | 思维导图 | 中；仅在出现 markmap 块时懒加载 | MIT |
| `remark-math@^6` + `rehype-katex@^7`（带 `katex`） | 公式 | 中；同样只在检测到公式时才挂插件 | MIT |
| `rehype-highlight@^7`（`lowlight` / highlight.js） | 代码高亮 | 小；只注册常用语言子集（ts/js/py/rust/bash/json/sql/go/yaml/diff） | BSD-3 |

裁决（2026-12-07）：思维导图走 markmap；Mermaid 自带的 `mindmap` 不刻意屏蔽（模型写了照样能出图），但格式声明只引导 markmap。

### 3.2 组件拆分（同目录，不新增抽象层）

```text
frontend/src/components/chat/
  MarkdownText.tsx        # 挂插件 + components.code 分派（保持 <100 行）
  MarkdownCodeBlock.tsx   # 新：语言标签 + 复制按钮 + 高亮；mermaid / markmap 分派给下面两个
  MermaidBlock.tsx        # 新：图 / 源码切换、放大、失败回退
  MarkmapBlock.tsx        # 新：思维导图；折叠、图 / 源码切换、全屏
  DiagramFrame.tsx        # 新：两类图共用的外框（工具条、源码视图、失败文案、全屏遮罩），避免两份重复 JSX
frontend/src/lib/
  mermaidRender.ts        # 新：懒加载单例、initialize、串行 render 队列、主题变量映射
  markmapRender.ts        # 新：懒加载、Transformer（禁外链插件）、主题变量映射
frontend/tests/
  MarkdownText.test.tsx   # 新
  MermaidBlock.test.tsx   # 新（mock lib/mermaidRender）
  MarkmapBlock.test.tsx   # 新（mock lib/markmapRender）
```

`MarkdownText` 签名保持 `{ text }`，新增可选 `streaming?: boolean`（默认 `false`），三个调用方只有 `MessageBubble` 传值，其余零改动。

### 3.3 Mermaid 渲染规则

1. 只认围栏语言 `mermaid`（大小写不敏感）；其它语言一律当普通代码。
2. `mermaid.initialize({ startOnLoad: false, securityLevel: "strict", theme: "base", themeVariables })`；`strict` 关闭点击回调与 HTML 标签，SVG 经内置 DOMPurify 清洗后再插入。
3. `themeVariables` 运行时从 CSS 变量（`--ink` / `--line` / `--card` / `--accent`）读取，跟随浅色 / ink 主题；主题切换时重渲染。
4. 渲染串行化：mermaid 全局状态不支持并发 `render`，`mermaidRender.ts` 内部排队。
5. **流式**：`streaming=true` 且该块围栏未闭合时只显示源码 + 「图表生成中」；围栏闭合后 300ms 防抖再渲染。避免每个 token 触发一次解析报错。
6. **失败**：解析失败显示源码 + 一行稳定文案「图表语法有误，已显示源码」（AGENTS §10 可诊断，`console.warn` 带错误摘要）；不白块、不吞错。
7. 交互：右上角「图 / 源码」切换、「复制源码」；点击图放大到全屏遮罩（复用现有 dialog 模式，`Esc` 关闭，键盘可达）。
8. 尺寸：SVG `max-width: 100%`，横向超宽时容器 `overflow-x-auto`；气泡 `max-w-[min(88%,640px)]` 不变。

### 3.3b 思维导图规则（markmap）

1. 只认围栏语言 `markmap`；内容是普通 Markdown 标题 / 列表，例如：

   ````text
   ```markmap
   # 搬家
   ## 证件
   - 户口
   - 社保
   ## 物品
   - 打包
   ```
   ````

2. `Transformer` **只启用不联网的内置插件**。markmap-lib 的部分插件（katex、prism 等）会从 CDN 拉脚本和样式，违反 Local-first 且会被生产 CSP 拦下，必须显式排除；M0 用断网环境验证零外部请求。
3. 交互：节点可点击折叠 / 展开；气泡内**关闭滚轮缩放**（否则抢消息流滚动），只保留拖拽平移和「适应宽度」按钮；全屏遮罩里再开滚轮缩放。
4. 尺寸：气泡内固定高度（约 320px，`max-h` 可调），宽度跟气泡；初次渲染后 `fit()`。
5. 配色：节点线条色从 `--accent` / `--ink` / `--line` 读取，跟随主题；不引 markmap 默认主题 CSS（其样式由 markmap-view 以内联 `<style>` 注入，已被 `style-src 'unsafe-inline'` 允许）。
6. 流式、失败、图 / 源码切换、复制源码：与 Mermaid 同一套规则，外框由 `DiagramFrame` 统一。

### 3.4 公式规则（对齐 Cursor）

- 块级：`$$…$$`、`\[…\]`；行内：`\(…\)`。
- **单 `$` 不当公式**（`remark-math` 的 `singleDollarTextMath: false`），避免「¥5 和 $10」被误吞。
- `\[ \( ` 写法 remark-math 原生不识别，渲染前做一次**代码区外**的定界符归一化（跳过围栏与行内代码，规避 WorkBuddy 修过的同类 bug）。
- 输出优先 `output: "mathml"`：macOS WKWebView 原生渲染 MathML，**不需要引入 KaTeX CSS 与字体**，符合「不新建零散 CSS」；M2 验收若观感不达标，再改 `htmlAndMathml` 并在 `globals.css` 引入 KaTeX 样式（届时 PR 说明）。
- 解析失败：KaTeX `throwOnError: false`，原样显示 TeX 源码并标红。

### 3.5 代码块

- 头部一行：语言标签（无则 `text`）+「复制」按钮；复制成功 1.5s 内显示「已复制」。
- 高亮配色走 theme token（`globals.css` 已有色板内补 `hljs-*` 少量映射），不引入 highlight.js 主题 CSS。
- 无语言或未注册语言：不自动猜测（`detect: false`），避免误着色。

### 3.6 安全与 CSP（AGENTS §1 / §9）

| 项 | 结论 |
|---|---|
| raw HTML | 继续关闭（不加 `rehype-raw`） |
| CSP | **不改**。懒加载 chunk 来自 `'self'`；SVG 内联 `<style>` 已被 `style-src 'unsafe-inline'` 允许；MathML 无外部资源 |
| 需 M0 验证 | mermaid / markmap 在生产 CSP（无 `unsafe-eval`）下能否运行；markmap 零外部请求。任一不满足，**停下回报，不放宽 CSP** |
| 链接 | 保持 react-markdown 默认 `urlTransform`（过滤 `javascript:` 等） |
| 数据 | 渲染全在本地 WebView，不上传任何内容 |

### 3.7 模型侧（M3，已裁决做）

模型不会自己知道要用 markmap，必须告知。

- **落点**：`src-tauri/src/persona/prompt.rs::env_segment`（环境段，「系统注入，不可变」）。界面能渲染什么是客户端事实，不属于人格卡；放环境段也满足 §3「人格独立于模型 / 不跨层复制」，本地和云端两条管线都已经拼它，不另起副本。
- **文案草稿**（一行，控制在约 80 字）：
  `界面可渲染：```mermaid 流程/时序图、```markmap 思维导图（标题+列表）、公式用 \( \) 与 $$ $$；只在用户要图或结构确实复杂时才用。`
- 后半句是为了不让闲聊动不动出图（有温度 agent 的语气优先）。
- 这只是输出格式，不涉及 `tools[]`，不触碰模型调用约束。
- 影响面：`env_segment` 现有单测若断言整段字符串需同步更新；Rust 质量门 `pnpm check` + 相关 `pnpm test`。

---

## 4. 里程碑

| 阶段 | 内容 | 验收 |
|---|---|---|
| **M0 spike** | 装依赖；在 `pnpm tauri build` 产物（生产 CSP）里渲染 flowchart / markmap / 公式各一例；断网验证 markmap 零外部请求；量懒加载 chunk 体积 | 生产包可渲染、CSP 无报错、无外部请求；体积记录回填本文 |
| **M1 图表 + 思维导图** | `mermaidRender.ts` / `markmapRender.ts`、`MermaidBlock` / `MarkmapBlock` / `DiagramFrame`、`MarkdownCodeBlock` 分派；流式防抖；失败回退；图 / 源码切换、复制、全屏；markmap 折叠 | 三处入口均渲染；流式无闪错；坏语法显示源码 + 文案；气泡内滚轮不被导图吞掉；单测覆盖分派 / 失败 / 流式 |
| **M2 公式 + 高亮 + 复制** | remark-math + rehype-katex（MathML）、定界符归一化、rehype-highlight、复制按钮 | `\(…\)` / `\[…\]` / `$$` 渲染，单 `$` 原样；代码块内 `\[` 不被吞；单测覆盖 |
| **M3 格式声明** | `env_segment` 加一行能力声明；同步单测 | 「画个 X 的思维导图」本地 / 云端各抽检 3 次出 markmap；闲聊 5 轮不无故出图 |

质量门：前端 `cd frontend && npx tsc --noEmit && npm run test && npm run lint`；M3 加根目录 `pnpm check` + 相关 `pnpm test`；文件 ≤ 700 行。

---

## 5. 裁决记录（2026-12-07）

1. **新增依赖**：全部同意（mermaid、markmap-lib + markmap-view、remark-math + rehype-katex、rehype-highlight），按 M0→M3 分批引入。
2. **思维导图**：用 markmap（可折叠、吃 Markdown 列表），不用 Mermaid `mindmap`。
3. **M3**：做，落点为环境段。

---

## 6. 风险

| 风险 | 缓解 |
|---|---|
| mermaid 体积大 | 只在出现 mermaid 块时动态 `import()`；产物预览 / skill 预览同享一个 chunk |
| 本地小模型 mermaid 语法错误率高 | 失败回退源码 + 文案；不尝试「自动修复」 |
| mermaid 生产 CSP 不兼容 | M0 先验；不兼容则停下回报，不放宽 CSP |
| markmap 插件偷偷拉 CDN | Transformer 白名单插件；M0 断网验证；单测断言插件列表 |
| 格式声明让闲聊也出图 | 文案限定「用户要图或结构复杂时」；M3 抽检闲聊 |
| 长会话多图重渲染卡顿 | 渲染结果按「源码 + 主题」缓存；离屏块 `IntersectionObserver` 延迟渲染（M1 视实测决定是否需要） |
