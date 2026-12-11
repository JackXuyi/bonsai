# 方案：HTML 生成、预览与下载闭环

| 文档信息 | 内容 |
|---|---|
| 版本 | v1 |
| 日期 | 2026-12-11 |
| 状态 | **已实施** M1–M3（2026-12-11）；M0 真机 WebView 签收仍待 L3 勾选 |
| 上游 | [`plan-md-rich-render/v2`](../../plan-md-rich-render/v2/index.md)（HTML 沙箱权威）；[`plan-artifact-preview/v1`](../../plan-artifact-preview/v1/index.md)；[`plan-task-delivery/v1`](../../plan-task-delivery/v1/index.md)；[`plan-files/v3`](../../plan-files/v3/index.md)；另存先例 [`plan-data-portability/v1`](../../plan-data-portability/v1/index.md)（`rfd` `save_file`） |
| 定位约束 | Chat-first；只读预览；路径 / 正文经 Rust；本地零 `tools[]`；能力一份权威；**不**另起平行 iframe / 生成工具栈；下载走系统另存对话框，**不**扩 WebView 写盘 scope |
| 一句话 | **在已有「围栏预览 + 产物 `.html` 沙箱」上，收口生成约定、相对图、验收入口，并补「另存到用户自选位置」下载能力；仍不做可执行小应用平台。** |

---

## 0. 结论先讲

### 0.1 基线（已实施，不算本方案工期）

| 能力 | 权威落点 | 状态 |
|---|---|---|
| 气泡 ```` ```html ```` → 沙箱 iframe | `MarkdownCodeBlock` → `HtmlPreviewFrame`；`htmlPreview.prepareHtmlSrcdoc` | **已有** |
| 产物 `.html` / `.htm` 右侧只读预览 | `artifact_preview` `kind=html` → 同组件 `tall` | **已有** |
| 源码 / 预览切换、全屏、复制源码 | `DiagramFrame` | **已有** |
| 空 `sandbox` + 注入 CSP；剥 `javascript:` / meta refresh | `htmlPreview.ts`；单测锁行为 | **已有** |
| 云端落盘 | `fs_write`；`html`/`htm` ∈ `TEXT_EXTENSIONS`；产物条投影 | **已有** |
| 打开 / 访达显示 | `artifact_open` / `artifact_reveal` | **已有**（系统打开 ≠ 另存下载） |
| 模型提示 | `persona/prompt.rs` env：「```html 预览」 | **已有** |
| 系统另存对话框先例 | `portability_export` / faceskins 等用 `rfd::AsyncFileDialog::save_file` | **可复用模式** |

**不重做渲染栈。** 预览语义仍以 md-rich v2 §3.5 为准；本方案补**生成约定、相对资源、验收入口、下载另存、真机签收**。

### 0.2 本方案要解决的真实缺口

用户说「帮我做一页 HTML」时，今天常见断点不是「看不了」，而是：

1. **生成策略不清**：围栏草稿 vs `fs_write` 落盘何时用，模型常吐 CDN / 外链脚本 → 沙箱里空白或丑。
2. **相对图裂**：笔记旁 `img src="fig.png"` 在沙箱里解析不到（v2 已写可选增强，**未做**）。
3. **验收摩擦**：写成功不提示打开预览；用户要自己点产物条文件名。
4. **带不走**：只有「打开」（交给系统默认应用）和「访达显示」；**没有**「另存到下载文件夹 / 自选路径」。围栏草稿更只能复制源码，无法一键存成 `.html` 文件。
5. **真机未签**：富渲染抽检过 Chrome 同 CSP；**正式 `tauri build` WebView 的 HTML 沙箱未复验**。
6. **本地模式只能围栏**：不能 `fs_write`（硬约束，本方案不破，只诚实引导）；因此围栏侧「下载」对本地模式尤其关键。

### 0.3 产品边界（硬）

| 做 | 不做 |
|---|---|
| 静态排版 HTML（笔记、卡片、一页纸、简单表格+CSS） | Claude Artifacts 式可交互 SPA / JSX / React 预览 |
| 围栏即时预览 + 工作区 `.html` 产物预览 | 无落盘 ephemeral 第二面板产品形态 |
| 内联 CSS / `data:` 图 /（本方案）相对图经 Rust 替换 | iframe 内联网、CDN、外链字体 |
| 写成功后**可点**「预览」软提示 | 默认强弹预览打断对话 |
| **另存下载**：产物路径复制到用户自选位置；围栏源码另存为 `.html` | 静默写入 `~/Downloads`（无对话框）；浏览器 `<a download>` 当主路径；WebView 直写任意盘 |
| 个人 Skill / 提示约束「沙箱友好写法」 | 新 builtin `generate_html`（平行权威） |
| 空 sandbox 保持默认 | 默认 `allow-scripts`；`rehype-raw`；扩主 CSP `img-src https:`；扩 `assetProtocol` 到 workspace |

对齐 roadmap「停新垂直」：本方案是 **既有富渲染 + 任务交付线上的收口增强**，不是新垂直。

---

## 1. 用户可感知结果

做完后，用户应能：

1. 说「整理成一页好看的 HTML 笔记」→ 云端 Do 模式经 `fs_write` 落到 `workspace/**/*.html`，产物条出现文件名。
2. 点文件名（或写成功后的「预览」）→ 右侧看到**排版结果**，可切源码，脚本不跑。
3. 只想看草稿、不落盘 → 助手用 ```` ```html ````，气泡内直接预览。
4. HTML 里引用同目录 `img`（相对路径）→ 预览里能显示（经 Rust `media_data_url`，与 Markdown 图同源路径门）。
5. **下载**：
   - 产物：预览头 / 产物条点「下载」→ 系统另存对话框（默认文件名=`basename`）→ 选位置后得到完整文件副本。
   - 围栏：预览框工具条点「下载」→ 另存对话框（默认 `preview.html` 或标题衍生名）→ 把**当前源码**写成 `.html`（不依赖云端 `fs_write`）。
6. 取消对话框 → 无副作用、无错误 toast（或极轻「已取消」）；失败有稳定文案。
7. 本地模式要工具写盘时 → 诚实说开云端；仍可用围栏预览 + **围栏下载**带走文件。
8. 失败路径有稳定文案（太大、敏感、区外、不支持、写目标失败），不白屏。

---

## 2. 三入口模型（生成 × 预览 × 下载）

```text
                    ┌─ 本地模型 ─────────────────────────────┐
用户要 HTML 页 ──┤     仅 ```html 围栏 → HtmlPreviewFrame    │
                    └─ 云端 + fs 开关 ───────────────────────┘
                              │
                              ├─ 草稿 / 问答内嵌 → ```html（不落盘）
                              │         ├ 预览
                              │         └ 下载 → save_text_as（源码另存）
                              └─ 可验收交付 → fs_write(*.html)
                                        → artifacts 投影
                                        → 点名 / 软提示 → artifact_preview
                                              ├ HtmlPreviewFrame
                                              └ 下载 → artifact_save_as（路径复制）
```

| 场景 | 生成方式 | 预览入口 | 下载入口 |
|---|---|---|---|
| 「先出个样子看看」 | 围栏 ```` ```html ```` | 气泡内嵌 | 工具条「下载」→ 源码另存 |
| 「写成文件给我」 / 再改一版 | `fs_write` / `fs_edit` | 产物条 → 右侧预览 | 预览头 / 产物条「下载」→ 路径另存副本 |
| 本地模式 | 仅围栏 | 气泡 | **围栏下载**（不要求云端写盘） |

**禁止**：command 层另写「生成 HTML」；前端另解析一套 HTML；预览 / 下载绕开 `resolve_openable` 直读盘；用 `<a download>` / `blob:` 当产物下载主路径（CSP / 权限与大文件都不合适）；静默写用户主目录。

---

## 3. 设计

### 3.1 沙箱契约（沿用 v2，本方案不放宽）

```html
<iframe sandbox="" srcdoc="…" title="HTML 预览" />
```

注入 CSP（无文档自带 CSP 时）：

`default-src 'none'; img-src data: blob:; style-src 'unsafe-inline'; font-src data:; base-uri 'none'; form-action 'none'`

主防线仍是空 sandbox。预处理继续剥 meta refresh / `javascript:`。

**本版明确不做** `allow-scripts`。若 L3 出现「必须跑页内 JS」刚需，另开 `plan-md-rich-render/v3` 或本领域 v2，且 **仍不加** `allow-same-origin`，PR 写攻击面（AGENTS §9）。

### 3.2 沙箱友好生成约定（模型侧）

在 `env_segment` 现有「```html 预览」上**收紧一行**（控制总长，不另开大段）：

- 可预览：语义 HTML + **内联 CSS**；图用 `data:` 或同工作区相对路径。
- **不要**：外链 script/CSS/字体 CDN、依赖 JS 的交互、整页框架脚手架。
- 要落盘时：`fs_write` 到 `workspace/` 下合理路径（如 `notes/*.html` / `exports/*.html`）；草稿用围栏；用户可自行「下载」带走。

可选（M2）：个人 Skill 包「html-onepager」教结构模板与禁区——**Skill 只消费 `fs_*`，不平行实现写盘**。

### 3.3 相对资源解析（本方案核心工程项）

v2 §3.5.2 写明「M5 可增强」——本方案 **纳入必做**。

| src | 处理 |
|---|---|
| `data:` / `blob:` | 保留 |
| `http(s):` | **不**在 iframe 内加载；可保留属性但 CSP 禁网 → 裂图；后续若要代拉，复用 `media_fetch_url` 替换为 `data:`（**本 v1 不做远程代拉进 HTML**，避免把笔记 HTML 变成静默出站面；远程图请模型改 `data:` 或先落盘） |
| 相对 / 无 scheme 本地路径 | `media_data_url`；`base_dir` = 产物文件父目录；围栏气泡无 base → 相对**工作区根** |
| `javascript:` 等 | 已有剥离 |

实现落点（同层扩展，不新抽象层）：

1. `frontend/src/lib/htmlPreview.ts`：解析 `img[src]`（及可选 `source[src]`），收集待解析列表。
2. 前端对每个路径 `invoke media_data_url`（已有 command）；成功则改写为 `data:` 再 `prepareHtmlSrcdoc`。
3. 产物预览传入 `baseDir`（`ArtifactPreview` 已知 path 可推父目录）；气泡围栏不传或传 workspace 根（若前端已有工作区根 IPC，复用；没有则气泡内相对路径失败时显示占位，不发明第二路径门）。
4. 并发上限与失败占位：单文件待解析图 **≤ 32**；单图失败不影响整页其余内容。
5. 大小 / 扩展名 / 区外：全部吃 `media_*` 既有错误，不复制校验。

**SVG**：继续只允许经 `media_data_url` 以 `data:image/svg+xml` 进 `<img>`，禁止把 SVG 当 HTML 嵌入。

**下载与相对图**：另存的是**源文件字节**（产物）或**围栏源码**，**不**把预览期替换后的 `data:` 内联巨页当作下载内容（避免下载文件暴涨、与磁盘真相不一致）。用户若需要「自包含单文件」，应通过「再改一版」让模型把图打成 `data:` 后再下载。

### 3.4 写成功后的验收提示（软）

| 项 | 裁决 |
|---|---|
| 默认 | **不**因写成功自动打开预览（沿 artifact-preview） |
| 新增 | 产物条上，对 `.html` / `.htm` 增加「预览」动作（或文件名旁次要按钮），与点文件名等价 `setArtifactPreviewPath` |
| 文案 | 稳定：「预览」；错误仍走 `artifactErrText` |
| 窄窗 | 仍走浮层，不新抽屉引擎 |

实现：`ArtifactBar` / `ArtifactActions` 最小改动；`uiStore` API 不变。

### 3.5 下载 / 另存（本方案新增核心）

#### 3.5.1 产品语义

「下载」= **系统另存为（Save Panel）**，把一份用户可见的 HTML 落到用户自选路径。

| 来源 | Command | 行为 |
|---|---|---|
| 已落盘产物（任意可 `resolve_openable` 的文件；UI 本期先挂 HTML，实现按通用产物做） | `artifact_save_as { path }` | 校验源 → `rfd` 另存（默认名=`文件名`）→ **字节复制**到目标；不改源文件 |
| 围栏 / 预览框内源码（无路径或用户只要当前文本） | `artifact_save_text { suggested_name?, content, kind? }` | 校验 content → `rfd` 另存 → **写入**目标文件 |

对齐既有 `portability_export`：对话框在 **Rust** 里起；取消返回稳定码（如 `artifact_save_canceled`），前端 **不**当失败 toast（或静默）。

#### 3.5.2 `artifact_save_as`（路径复制）

步骤全部在 Rust：

1. `resolve_openable`（与 open / reveal / preview 同一门）→ 区外 `artifact_outside`。
2. 不存在 → `artifact_not_found`；目录 → `artifact_is_dir`。
3. 敏感扩展名 / `.env*` → `artifact_sensitive`，**拒绝另存**（密钥不得经「下载」流出到用户随手放的位置之外的二次扩散——与「不回正文给 WebView」一致：敏感文件连另存也不开）。
4. 大小上限：**32 MiB**（复制流式或整读；超过 `artifact_too_large`）。HTML 笔记远低于此；上限防误点到巨大二进制。
5. `rfd::AsyncFileDialog::new().set_file_name(basename).add_filter(…)。save_file().await`；取消 → `artifact_save_canceled`。
6. 目标与源为同一路径 → 直接 Ok（no-op）或提示已在该处；目标已存在由系统对话框「替换」语义处理。
7. 复制失败 → `artifact_save_failed:…` 稳定中文。
8. 成功返回 `{ path: String }`（用户选中的目标路径，供 toast「已保存到 …」；**日志不打文件正文**）。

过滤器（HTML 场景）：`HTML` → `html`/`htm`；通用实现可按扩展名映射，未知则「所有文件」。

**不做**：把目标路径写回产物清单；不改 `tool_calls`；不触发「再改一版」。

#### 3.5.3 `artifact_save_text`（围栏源码另存）

WebView 会传入 `content`（不可信），必须校验后再写：

1. `content` 非空；UTF-8；长度上限 **512 KiB**（与 HTML 预览 cap 对齐）→ 超限 `artifact_text_too_large`。
2. `suggested_name`：只取 basename；禁止路径分隔符；默认 `preview.html`；若无扩展名则补 `.html`；扩展名必须落在 **另存白名单**（本期：`html` / `htm`；可预留 `md` / `txt` 但不在本方案 UI 暴露）。
3. `kind` 可选，仅用于 filter 文案；权威仍是扩展名白名单。
4. 同样走 `rfd` `save_file`；写入用 `std::fs::write`（或先写临时再 rename）；失败码同前缀。
5. **不**经 `resolve_openable`（无源路径）；**不**自动写入应用 `workspace/`（那是 `fs_write` 的权威路径；本 command 只服务「人点下载」）。

与「能力一份权威」：这不是第二套 `fs_write`。`fs_write` 服务模型工具、审计与产物投影；`artifact_save_*` 服务**人**的另存 UX，不进 `tool_calls`、不出现在产物条（除非用户之后又让模型去读那个外部路径——那是 roots 问题，另案）。

#### 3.5.4 UI 挂载点

| 位置 | 控件 | 调用 |
|---|---|---|
| `ArtifactPreview` 顶栏（有 path） | 「下载」旁挂在「打开 / 访达」旁 | `artifact_save_as(path)` |
| `ArtifactBar` / `SessionArtifacts`（`.html`/`.htm`） | 「下载」 | 同上 |
| `HtmlPreviewFrame` / `DiagramFrame` `extraActions`（围栏或预览内） | 「下载」 | 有关联 path 时优先 `save_as`；否则 `save_text(source)` |

文案稳定：**「下载」**（macOS 实际是另存面板，文案跟竞品「下载」心智对齐，不叫「导出」以免与数据可携带 zip 混淆）。

成功 toast：`已保存` 或 `已保存到 {basename}`；取消无 toast；失败 `artifactErrText`。

键盘：按钮可聚焦；对话框本身走系统可达性。

#### 3.5.5 相对资源包？（明确不做）

「下载 zip（html + 旁路图片）」**本 v1 不做**。理由：范围膨胀、与 portability zip 语义混淆、相对图未解析完时包不完整。M1 相对图只服务预览；自包含需求走模型内联 `data:`。

### 3.6 截断与上限

| 项 | 值 | 说明 |
|---|---|---|
| 产物 HTML 预览正文 | 512 KiB（已有） | 超则截断 + 提示打开完整文件；**下载仍是完整源文件**（受 save_as 32 MiB 帽） |
| 围栏另存 | 512 KiB | 与预览 cap 一致 |
| 围栏预览 UI | 跟消息体；流式 `pending` 先源码 | 沿 DiagramFrame；pending 时「下载」可禁用或存当前源码 |
| iframe 高度 | 气泡 ~320px；产物 `tall` ~min(70vh,640px) | 已有；本方案不改除非 L3 反馈 |

### 3.7 信任边界清单（PR 必写）

| 面 | 本方案变化 |
|---|---|
| 主 WebView CSP | **不改** |
| iframe sandbox | **不改**（仍空） |
| 相对图 | 预览前批量 `media_data_url`（本地读图 → data）；非新出站 |
| 远程图进 HTML | **本 v1 不做** |
| 下载 | 新增 `artifact_save_as` / `artifact_save_text`；源路径门与 open 同源；正文另存有大小 / 扩展名白名单；敏感文件拒绝另存；目标路径由 **用户在系统对话框中选择**（非 WebView 指定绝对路径） |
| 密钥 | `artifact_sensitive`：不回预览正文、**不允许另存** |
| Capability | 不新增前端 fs scope；`rfd` 在 Rust 进程内，与 portability 同模式 |

---

## 4. 里程碑

| 阶段 | 内容 | 验收 |
|---|---|---|
| **M0 真机签收** | L3：`tauri build` WebView 下围栏 + 产物 `.html`；`alert` 不执行；源码切换；截断文案 | **待勾**；Chrome 抽检不顶替 |
| **M1 相对图** | `htmlPreview` + `baseDir`；产物 HTML 旁图可见；区外/过大失败不影响整页 | **已实施**（2026-12-11） |
| **M2 生成约定 + 验收入口** | env 文案收紧；产物条 / 会话抽屉 HTML「预览」；（Skill 模板未做，非必须） | **已实施**（2026-12-11） |
| **M3 下载另存** | `artifact_save_as` + `artifact_save_text`；预览头 / 产物条 / 围栏工具条「下载」；取消码；敏感拒绝；单测 | **已实施**（2026-12-11） |
| **M4（可选）** | 围栏气泡相对路径相对工作区根；预览高度/空态微调；「下载」扩展到非 HTML 文本产物 UI | 未做 |

顺序：M0 可与 M1 并行；M3 不依赖 M1（下载不吃替换后的 data:）；M2 与 M3 可同窗口。**不**做脚本放行里程碑。

质量门（改动范围适用）：

- 前端：`cd frontend && npx tsc --noEmit`；`npm run test`；改组件 `npm run lint`
- Rust：`artifact_save_*` → 根目录 `pnpm check` + 相关 `pnpm test`（对话框可用 tempfile 路径测复制/校验逻辑；rfd 本身可抽 `save_dest` 注入或测纯函数校验）
- 单文件 ≤ 700 行；`htmlPreview.ts` / `artifacts` 变厚则同层拆分，不新抽象层

---

## 5. 文件落点（预期 diff 面）

| 路径 | 变更 |
|---|---|
| `frontend/src/lib/htmlPreview.ts`（+ 可选拆分） | 收集 / 替换相对 `img[src]`；导出 async `prepareHtmlSrcdocWithMedia` |
| `frontend/src/components/chat/HtmlPreviewFrame.tsx` | 支持 `baseDir?`；加载态；「下载」经 `extraActions` 或内嵌 |
| `frontend/src/components/chat/DiagramFrame.tsx` | 可选统一「下载」槽位（若与复制并列） |
| `frontend/src/components/chat/ArtifactPreview.tsx` | 传 `baseDir` / `tall`；顶栏「下载」 |
| `frontend/src/components/chat/ArtifactBar.tsx` / `ArtifactActions.tsx` / `SessionArtifacts.tsx` | HTML「预览」+「下载」 |
| `frontend/src/lib/commands.ts` + `types` | `artifactSaveAs` / `artifactSaveText` |
| `src-tauri/src/artifacts/mod.rs`（或同层 `save.rs`） | `artifact_save_as` / `artifact_save_text`；注册 `lib.rs` |
| `src-tauri/src/persona/prompt.rs` | env 一行收紧 |
| `frontend/tests/…` + Rust 单测 | 锁 sandbox、替换、剥离、另存校验 / 取消 / 敏感 |

**不改**：`tauri.conf.json` CSP；`assetProtocol.scope`；新建 generate command；capabilities 前端 fs 写权限。

---

## 6. 裁决记录

### 2026-12-11（v1 草案）

1. **基线承认**：渲染与沙箱以 md-rich v2 M5 为权威；本方案不重做。
2. **定位**：静态可交付 HTML，非交互 Artifact 平台。
3. **相对本地图必做**；**HTML 内远程图代拉本版不做**。
4. **不**默认 `allow-scripts`；不 `rehype-raw`；不扩主 CSP。
5. **不**自动强弹预览；只加等价「预览」软入口。
6. **不**新增 `generate_html` 工具；生成权威仍是围栏 + `fs_*`。
7. 与 roadmap「停新垂直」一致：收口增强，不单独立项为新能力域营销名；文档域名 `plan-html-preview` 仅便于检索。

### 2026-12-11（补充：下载）

8. **下载 = 系统另存**，权威在 Rust + `rfd`；对齐 `portability_export`，不走 WebView `<a download>` 主路径。
9. 拆两条 command：`artifact_save_as`（有路径复制）与 `artifact_save_text`（围栏源码）；**不是**第二套 `fs_write`（不进审计产物投影）。
10. 敏感文件拒绝另存；围栏正文 ≤512KiB；路径复制 ≤32MiB。
11. 下载内容 = 磁盘/源码真相，**不含**预览期替换的 `data:` 图。
12. **不做**「html+图 zip 打包下载」；不做静默写入 `~/Downloads`。

### 2026-12-11（实施回填）

13. M1–M3 合入代码：`htmlPreview` 相对图、`env_segment` 收紧、产物「预览/下载」、`artifact_save_*` + UI；可选 Skill 与 M0/M4 未做。

---

## 7. 风险

| 风险 | 缓解 |
|---|---|
| 相对图批量 invoke 拖慢预览 | 上限 32；并行；缓存沿 media LRU（若已有） |
| 模型仍吐 CDN 页 | env + Skill；预览空白时源码可见，用户可「再改一版」要求内联 |
| 异步准备导致高度跳动 | 固定最小高度 / pending 态；对齐 mermaid 流式策略 |
| 被要求做成「能跑 JS 的小应用」 | 指向本 §0.3；另开版本讨论攻击面，不在本 v1 偷加 sandbox 值 |
| 与 artifact-preview 文案冲突 | 历史「HTML 不当页渲染」已被 md-rich v2 收窄；本方案继续以沙箱只读为准 |
| 围栏 `content` 从 WebView 传入被滥用 | 大小帽 + 扩展名白名单 + 只写用户对话框选中路径；不接受前端指定绝对目标路径 |
| 用户以为「下载」含相对图 | UI / 文档说明另存为源码；自包含需内联；本 v1 不做 zip |
| 「下载」与「打开」心智重叠 | 打开=系统默认应用查看；下载=副本落到自选位置；文案并列不合并 |

---

## 8. 对既有文档的关系

| 文档 | 关系 |
|---|---|
| [`plan-md-rich-render/v2`](../../plan-md-rich-render/v2/index.md) | HTML **沙箱与渲染**权威不变；本方案消费并完成其「相对图可选」项 |
| [`plan-artifact-preview/v1`](../../plan-artifact-preview/v1/index.md) | 布局 / 打开语义不变；增加 HTML 预览软入口与「下载」 |
| [`plan-task-delivery/v1`](../../plan-task-delivery/v1/index.md) | 交付物类型显式包含个人 HTML 一页纸；带走方式补另存 |
| [`plan-data-portability/v1`](../../plan-data-portability/v1/index.md) | 复用 `rfd` 另存模式；**不**混用 portability zip 语义 |
| [`roadmap-architecture-r2/v3`](../../roadmap-architecture-r2/v3/index.md) | 不抵触「停新垂直」；属富渲染 / 交付收口 |

索引更新见 [`docs/zh/index.md`](../../index.md)。
