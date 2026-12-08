# 方案：Markdown 富渲染（图表 / 思维导图 / 公式 / 图 / HTML）

| 文档信息 | 内容 |
|---|---|
| 版本 | v2 |
| 日期 | 2026-12-07 |
| 状态 | **已实施**（M0–M5，2026-12-07）。2026-12-08 生产 CSP 抽检：mermaid / markmap / 公式在无 `unsafe-eval` 下可渲染，无外链、无违规。载体是 Chrome 加载与正式 `csp` 同约束的页面，尚未在 `tauri build` WebView 里复验 |
| 上游 | [`v1`](../v1/index.md)（历史）；[`plan-artifact-preview/v1`](../../plan-artifact-preview/v1/index.md)；[`plan-chat-first-ui/v3`](../../plan-chat-first-ui/v3/index.md) |
| 相对 v1 | **补做**远程图、本地图、HTML 只读预览；其余裁决沿用（依赖全批、markmap、M3） |
| 定位约束 | 媒体与 HTML **经 Rust 校验后再进 WebView**；**不**把 `https:` 写进 `img-src`；**不**加 `rehype-raw`；HTML 只走沙箱 iframe；路径门与产物打开同源 |
| 一句话 | **气泡 / 产物 / skill 三处统一渲染：mermaid、markmap、公式、高亮代码、本地与远程图片；产物 `.html` 在沙箱里只读预览。失败退回源码或占位，不白屏。** |

---

## 0. 相对 v1 的变更

| 项 | v1 | v2 |
|---|---|---|
| 远程图片 | 不做（隐私） | **做**：Rust 代拉 → `data:`；默认自动加载，失败给占位 |
| 本地图片 | 不做 | **做**：`resolve_openable` 读字节 → `data:`；Markdown `![](相对/绝对)` + 产物图预览 |
| HTML 预览 | 不做 | **做**：产物 `.html` / `.htm` 沙箱 iframe；围栏 ```` ```html ```` 同理 |
| CSP | 「不改」 | **仍不开放** `img-src https:` / `frame-src *`；图用 `data:`，HTML 用 `srcdoc`（同源 iframe，靠 sandbox 隔离） |
| 攻击面 | 仅前端依赖 | 新增：Rust HTTP 出站（远程图）、图片字节下发、HTML 沙箱 |

v1 已裁决且本版不变：mermaid + markmap + 公式 + 代码高亮 + 环境段格式声明。

---

## 1. 现状与竞品（摘要）

渲染入口仍是 `MarkdownText.tsx`（`react-markdown` + `remark-gfm`），三处调用：气泡、产物预览、skill 预览。产物侧 `artifact_preview` 对图片 / HTML 现为 `unsupported` 或当纯文本。已有先例：`mcp_tool_image_data_url` 把受控路径编成 `data:` 给气泡，**不**扩 `assetProtocol`。

| 能力 | Cursor | WorkBuddy | bonsai |
|---|---|---|---|
| Markdown 图片 | 支持 | 支持（全屏 / 下载） | 裂图（CSP 无 `https:`；无本地路径解析） |
| HTML 预览 | — | 独立页签 / 缩放 | 产物当文本或不支持 |
| Mermaid / markmap / 公式 / 高亮 | 见 [v1 §1](../v1/index.md) | 见 v1 | 缺（本方案 M0–M3） |

---

## 2. 缺口与取舍

| 缺口 | 本方案 | 理由 |
|---|---|---|
| Mermaid / markmap / 公式 / 高亮 / 流式 | **做**（M0–M3，同 v1） | 已裁决 |
| 远程图片 | **做**（M4） | 模型常给图床 / 文档图；直接开 CSP `https:` 会让 WebView 裸连第三方。改由 **Rust 代拉**，WebView 只吃 `data:` |
| 本地图片 | **做**（M4） | 产物与笔记里的 `![](notes/a.png)`；路径门与打开同源，对齐 `mcp_images` 先例 |
| HTML 预览 | **做**（M5） | 对齐 WorkBuddy 产物能力；**只读沙箱**，不进 `rehype-raw`，不改编辑器定位 |
| 图表导出到磁盘 / 所见即所得编辑 | **不做** | 同 v1 |
| 远程图「点击才加载」开关 | **不做**（v2） | 先对齐竞品自动显示；若 L3 反馈隐私焦虑再加设置项 |

### 2.1 隐私与 Local-first（AGENTS §2）

远程图**必然**在展示时联系第三方（IP / 时间 / UA）。本方案的约束是：

1. **不静默、不默认上传用户数据**——只在用户可见内容里出现了远程 URL 时，由引擎代拉该 URL。
2. 请求**不带** Cookie / Authorization；只跟 URL 本身。
3. 拉取发生在 **Rust**，不把出站能力交给 WebView（CSP 仍禁止页面直连图床）。
4. PR 必须写明：这是「展示模型给出的远程资源」带来的出站面，不是遥测。

---

## 3. 设计

### 3.1 依赖（沿用 v1 裁决）

| 包 | 用途 | 加载 |
|---|---|---|
| `mermaid@^11` | 流程图等 | 出现 mermaid 块时懒加载 |
| `markmap-lib` + `markmap-view` | 思维导图 | 出现 markmap 块时懒加载 |
| `remark-math` + `rehype-katex` | 公式 | 检测到公式再挂 |
| `rehype-highlight` | 代码高亮 | 常用语言子集 |

媒体 / HTML：**不**新增 npm 依赖；消毒靠 iframe `sandbox` + 自写白名单，不引 DOMPurify 包（除非 M0 证明不够再议）。

### 3.2 组件与 Rust 面

```text
frontend/src/components/chat/
  MarkdownText.tsx          # 插件 + components 分派（code / img）
  MarkdownCodeBlock.tsx     # 高亮 / 复制；mermaid|markmap|html 分派
  MermaidBlock.tsx
  MarkmapBlock.tsx
  DiagramFrame.tsx          # 图共用外框
  MarkdownImage.tsx         # 新：解析 src → 本地/远程/data；加载态 / 失败占位 / 点击全屏
  HtmlPreviewFrame.tsx      # 新：sandbox iframe + srcdoc；缩放；失败占位
frontend/src/lib/
  mermaidRender.ts
  markmapRender.ts
  mediaUrl.ts               # 新：分类 src（data / http(s) / 相对路径）；封装 invoke
frontend/src/components/chat/ArtifactPreview.tsx  # kind=image|html 分支
src-tauri/src/artifacts/
  preview.rs                # 扩展 kind=image|html；图片不回 text，回 mime+可预览标记
  media.rs                  # 新：media_data_url（本地）/ media_fetch_url（远程）
```

`MarkdownText`：`{ text, streaming?: boolean }`；`MessageBubble` 传 `streaming`。

### 3.3–3.5 Mermaid / markmap / 公式 / 代码

与 [v1 §3.3–3.5](../v1/index.md) 相同，不重复。要点：mermaid `securityLevel: "strict"`；markmap 禁 CDN 插件；公式单 `$` 关闭；代码块复制 + 语言子集。

### 3.4 图片（Markdown `![](…)` + 产物）

#### 3.4.1 src 分类（`mediaUrl.ts`）

| src | 处理 |
|---|---|
| `data:image/…` | 直接用（CSP 已允许 `data:`） |
| `http://` / `https://` | `media_fetch_url` → `data:` |
| `asset:` / `blob:` | 直接用（皮肤等已有通道） |
| 相对路径 / 绝对路径（无 scheme） | `media_data_url`；相对路径相对**当前预览文件目录**，气泡内相对路径相对工作区根 |
| `javascript:` / 其它 scheme | 拒绝，显示「不支持的图片地址」 |

气泡里模型很少写相对路径；产物 `.md` 预览必须支持相对路径（笔记旁图）。`MarkdownText` 增加可选 `baseDir?: string`（产物预览传入父目录；气泡不传）。

#### 3.4.2 Rust：`media_data_url` / `media_fetch_url`

共用返回：`{ mime: string, data_url: string }`（或直接 `String` data URL，与 `mcp_tool_image_data_url` 对齐）。

**本地 `media_data_url { path, base_dir? }`：**

1. 拼路径后走 **`resolve_openable`**（与打开 / 预览同一门），区外 → `artifact_outside`。
2. 扩展名白名单：`png` / `jpg` / `jpeg` / `gif` / `webp` / `svg`。其它 → `media_unsupported`。
3. 大小上限 **2 MiB**（对齐 `mcp_images::MAX_IMAGE_BYTES`）；超限 → `media_too_large`。
4. MIME 由扩展名映射；`svg` 额外：**禁止**在未消毒时当 HTML 嵌脚本——SVG 以 `data:image/svg+xml` 进 `<img>`（浏览器对 img 内 SVG 脚本默认不执行），**不要**用 `iframe`/`innerHTML` 吃 SVG。
5. 读字节 → `data:{mime};base64,…`。不下发绝对路径给前端业务态以外的日志。

**远程 `media_fetch_url { url }`：**

1. 只允许 `http` / `https`；其余 scheme 拒绝。
2. 禁止私网 / 回环（`127.0.0.0/8`、`10/8`、`172.16/12`、`192.168/16`、`::1`、链路本地等）——防 SSRF 打本机服务。
3. 超时短（建议 10s）；最大下载 **2 MiB**；跟随重定向次数封顶（≤3），每跳再做私网检查。
4. `Content-Type` 必须以 `image/` 开头，或扩展名在白名单且魔数像图；否则拒绝（防把 HTML/JSON 当图）。
5. 不转发 Cookie；UA 用固定应用串；失败返回稳定错误码 `media_fetch_failed` / `media_blocked` / `media_too_large`。
6. 成功同样编成 `data:`。

缓存（SHOULD）：进程内按 URL / 路径 LRU，避免滚动重拉；不落盘（远程图落盘另议）。

#### 3.4.3 UI（`MarkdownImage`）

- 加载中：固定比例占位 + 「加载图片…」。
- 成功：`max-width: 100%`；点击全屏（与 DiagramFrame 全屏同模式，`Esc` 关）。
- 失败：一行稳定文案 + 可点的原始 URL / 路径（远程用 `<a>` 走系统打开，不在 WebView 内再导航）。
- `alt` 作无障碍名称。

#### 3.4.4 产物 kind = `image`

扩展 `artifact_preview`：

- 白名单图片扩展名 → `kind: "image"`，`text: None`，带 `bytes`；前端再调 `media_data_url` 显示，或预览响应直接带 `data_url`（若 ≤2MiB，可少一次往返；超限仍 `unsupported` +「打开」）。
- **裁决倾向**：预览响应直接带可选 `data_url`，图片不必二次 invoke；`ArtifactPreview` 结构加 `data_url: Option<String>`（markdown/text/html 为 `None`）。

### 3.5 HTML 预览

#### 3.5.1 入口

| 入口 | 行为 |
|---|---|
| 产物 `.html` / `.htm` | `artifact_preview` → `kind: "html"`，`text` 为源码（上限 **512 KiB**，超则截断并提示） |
| Markdown 围栏 ```` ```html ```` | `MarkdownCodeBlock` 分派 `HtmlPreviewFrame`（源码 / 预览切换，复用 DiagramFrame 工具条） |
| Markdown 内联 raw HTML | **仍不渲染**（不加 `rehype-raw`） |

#### 3.5.2 沙箱（硬约束）

```html
<iframe
  sandbox=""   <!-- 无 allow-scripts、无 allow-same-origin：脚本不跑、不拿父页 DOM -->
  srcdoc="…"
  title="HTML 预览"
/>
```

v2 **默认禁用脚本**（`sandbox=""`）。理由：产物 HTML 若允许脚本，即使用户信任工作区，也扩大 XSS / 外连面；静态排版、表格、基础 CSS 足够多数笔记。若验收发现「要跑图表的 HTML」刚需，再开 `allow-scripts` **且仍不加** `allow-same-origin`，并在 PR 写攻击面（AGENTS §9）。

`srcdoc` 注入前：

1. 若文档无 CSP，在 `<head>` 前插入：
   `default-src 'none'; img-src data: blob:; style-src 'unsafe-inline'; font-src data:; base-uri 'none'; form-action 'none'`
2. 去掉 `<meta http-equiv="refresh">`；去掉 `javascript:` 链接（简单正则 / 解析，不求完美，sandbox 是主防线）。
3. 相对图片：HTML 预览里**不**自动解析相对路径外连；用户要图请用 `data:` 或先让模型改成可预览资源。M5 可增强：对 `img[src]` 相对路径批量走 `media_data_url` 替换（可选，验收后再做）。

交互：预览 / 源码切换、宽度 100%、高度自适应上限（产物面板内滚）、全屏。不做应用内编辑。

### 3.6 安全与 CSP（总表）

| 项 | 结论 |
|---|---|
| `img-src` | **不**加 `https:` / `http:`；图全部变 `data:` / 已有 `asset:` |
| `assetProtocol.scope` | **不**扩大到整个工作区（避免任意文件被 WebView 直读） |
| raw HTML in MD | 继续关 |
| HTML 预览 | `srcdoc` + 空 `sandbox`；注入收紧 CSP |
| 远程拉取 | Rust；禁私网；MIME / 大小 / 超时 |
| 路径 | 一律 `resolve_openable` |
| 密钥文件 | 现有 `artifact_sensitive` 继续：图片 / HTML 也不回正文 |
| PR 说明 | 新增 Rust 出站（远程图）+ HTML 沙箱攻击面变化 |

M0 仍验证：mermaid / markmap 在生产 CSP（无 `unsafe-eval`）下可跑；不满足则停下，不放宽 CSP。

### 3.7 模型侧（M3）

落点仍是 `persona/prompt.rs::env_segment`。文案扩一行能力（控制总长）：

`界面可渲染：\`\`\`mermaid 图、\`\`\`markmap 思维导图（标题+列表）、\`\`\`html 预览、公式 \( \) / $$ $$、Markdown 图片；只在用户要图或结构复杂时用图表。`

---

## 4. 里程碑

| 阶段 | 内容 | 验收 |
|---|---|---|
| **M0 spike** | 装图表 / 公式依赖；生产 CSP 下 flowchart / markmap / 公式；断网 markmap；量 chunk | 同 v1；体积回填 |
| **M1 图表 + 思维导图** | Mermaid / markmap / DiagramFrame / 流式防抖 | 同 v1 |
| **M2 公式 + 高亮 + 复制** | remark-math / highlight / 复制 | 同 v1 |
| **M3 格式声明** | `env_segment` + 单测 | 抽检 markmap；闲聊不出图 |
| **M4 图片** | `media_data_url` / `media_fetch_url`；`MarkdownImage`；产物 `kind=image`；SSRF 单测 | md 内远程图显示；工作区相对图显示；私网 URL 拒绝；>2MiB 失败文案；三处入口一致 |
| **M5 HTML** | 产物 `kind=html`；`HtmlPreviewFrame`；围栏 html；sandbox + 注入 CSP | `.html` 产物右侧可见排版；脚本不执行（页内 `alert` 测）；源码可切换；截断提示 |

顺序：M0→M1→M2→M3→M4→M5。M4 / M5 可与 M2 并行，但不越过 M0。

质量门：前端 `tsc` / `test` / `lint`；Rust `pnpm check` + 相关 `pnpm test`；单文件 ≤ 700 行。`artifacts/preview.rs` 与新媒体模块同层拆分，不新抽象层。

---

## 5. 裁决记录

### 2026-12-07（v1）

1. 依赖全批引入；思维导图用 markmap；做 M3 环境段声明。

### 2026-12-07（v2）

1. **远程图片、本地图片、HTML 预览纳入本方案**（用户要求）。
2. 远程图：Rust 代拉 → `data:`，**不**放宽 `img-src`；禁私网。
3. 本地图：`resolve_openable` + data URL，**不**扩大 `assetProtocol`。
4. HTML：产物与 ```` ```html ```` 沙箱只读预览；**默认无脚本**；不加 `rehype-raw`。
5. 远程图默认自动加载（不做点击才加载）；隐私出站在 PR 说明。

---

## 6. 风险

| 风险 | 缓解 |
|---|---|
| 远程图出站被视作「默网」 | 仅展示用；PR / 本方案写明；不带 Cookie；可后续加开关 |
| SSRF | 私网黑名单 + 重定向再检查；单测覆盖 |
| 大图撑爆内存 | 2 MiB 硬顶；失败文案 |
| HTML 脚本打穿 | 空 sandbox；注入 CSP；单测 `alert` 不触发 |
| SVG XSS | 只当 `<img src=data:image/svg+xml>` |
| mermaid CSP / markmap CDN | M0 验证；不通过则停 |
| `ArtifactPreview` 带 data_url 变大 | 仅 image kind；超限不带、改打开 |
| 文件行数 | 新媒体逻辑进 `artifacts/media.rs` |

---

## 7. 对 plan-artifact-preview 的收窄修正

[`plan-artifact-preview/v1` §0 / §7](../../plan-artifact-preview/v1/index.md) 写「图片 / HTML 不当页面渲染」。本方案 **M4/M5 显式收窄该非目标**：

| 仍不做 | 改为做 |
|---|---|
| 图片画廊、PDF 文本层 | 单文件图片预览；md 内嵌图 |
| 应用内 HTML 编辑 | HTML **只读**沙箱预览 |
| 多标签工作台 | 仍一次一个产物路径 |

不改 artifact-preview 历史正文；以本 v2 为预览能力的后续权威。
