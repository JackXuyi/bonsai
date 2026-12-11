# 方案：产物 HTML 右侧铺满预览

| 文档信息 | 内容 |
|---|---|
| 版本 | v2 |
| 日期 | 2026-12-11 |
| 状态 | **已实施** M1–M3（2026-12-11） |
| 上游 | [`v1`](../v1/index.md)（生成 / 相对图 / 另存已实施）；[`plan-artifact-preview/v1`](../../plan-artifact-preview/v1/index.md)；[`plan-md-rich-render/v2`](../../plan-md-rich-render/v2/index.md) §3.5 |
| 定位约束 | Chat-first；只读；沙箱契约不变（空 `sandbox` + 注入 CSP）；**不**新开 Tauri `WebviewWindow`；**不**扩 `assetProtocol` / 主 CSP |
| 一句话 | **产物 `.html` 在右侧预览栏里铺满可视区（像内嵌浏览器页），去掉卡片壳与高度帽；气泡围栏预览保持小卡片。加载面仍是同源沙箱 iframe（srcdoc），不是第二系统窗口。** |

---

## 0. 结论先讲

### 0.1 现状问题（对应用户截图）

右侧 `ArtifactPreview` 已打开 `shoe-cabinet.html`，但真正排版被困在内层 **DiagramFrame 卡片**里：

1. 外层预览栏头（打开 / 访达 / 下载 / 全屏 / 关闭）
2. 内层再套「html · 源码 · 复制 · 全屏」工具条 + 圆角边框
3. iframe 高度写死 `h-[min(70vh,640px)]` → 出现**双重滚动条**，大图立面被裁切

用户要的「占用右侧全屏」= **对话右侧产物栏的内容区铺满**，不是再弹一个 OS 级窗口。

### 0.2 方案裁决

| 选项 | 裁决 | 理由 |
|---|---|---|
| **A. 右侧栏内沙箱 iframe 铺满** | **做（本版）** | 对齐截图诉求；复用 `prepareHtmlSrcdoc*`；不改信任边界 |
| **B. 新建 Tauri `WebviewWindow` 加载页面** | **不做** | 「右侧」语义是 ChatPane 旁栏，不是第二窗；新窗要 capability / URL 策略 / 焦点与关闭态；攻击面与复杂度不值 |
| **C. `asset:` / `file://` 直接打开磁盘 HTML** | **不做** | 须扩 `assetProtocol.scope` 到 workspace（AGENTS §9 明确禁止随意放大）；且绕过现有注入 CSP 管线 |
| **D. 系统浏览器打开** | **已有**（「打开」） | 保留；不替代应用内右侧验收 |

「可以考虑用 webview」在本产品里的正确落点：**主窗口 WebView 里的 sandbox iframe**（本来就是 WebKit/WebView 子帧），而不是再造一个 Tauri 子窗口。

### 0.3 产品边界

| 做 | 不做 |
|---|---|
| 产物 `kind=html`：内容区 `flex-1` 铺满，iframe `h-full w-full` | 气泡 ```` ```html ```` 也改成通栏（仍用 DiagramFrame 卡片） |
| 去掉产物栏内层 DiagramFrame 卡片壳 | 改沙箱：仍 `sandbox=""`，仍禁脚本 / 禁网 |
| 源码切换并入产物栏头或一条薄工具条 | 独立「HTML 编辑器」 |
| 可选：打开 HTML 时预览栏默认更宽 | 默认强弹；多标签 HTML 工作台 |
| 截断提示仍可见（512KiB） | 为铺满而放宽预览字节上限 |

---

## 1. 用户可感知结果

1. 点产物 `.html`「预览」→ 右侧栏在**标题行以下整块**显示排版结果，立面图可完整滚动（**仅 iframe 内一层滚动**）。
2. 不再出现内嵌小卡片的「html / 源码 / 复制 / 全屏」双层壳（复制仍可用：源码态选中或栏头「复制源码」）。
3. 栏头保留：打开、访达、下载、再改一版、栏全屏、关闭；另增 **源码 / 预览** 切换（仅 html）。
4. 气泡里的 ```` ```html ```` 观感不变（小预览卡）。
5. 安全行为不变：脚本不跑；相对图仍走 v1 的 `media_data_url` 替换。

---

## 2. 布局

```text
┌ ChatPane ─────────────────────────────────────────┐
│ 消息流 …          │ ArtifactPreview（html）         │
│                   │ ┌ header 文件名 + 动作 … ┐     │
│                   │ ├ 可选：源码 | 预览 薄条 ─┤     │
│                   │ │                         │     │
│                   │ │   iframe 铺满（srcdoc）  │     │
│                   │ │   仅此一处滚动           │     │
│                   │ └─────────────────────────┘     │
└───────────────────────────────────────────────────┘
```

裁决：

| 项 | 裁决 |
|---|---|
| 外层 body | `kind=html` 时：`flex-1 min-h-0 overflow-hidden`，**不要** `overflow-y-auto`（避免双滚） |
| iframe | `absolute inset-0` 或 `h-full w-full`；去掉 `min(70vh,640px)` |
| DiagramFrame | **产物路径**不包；**气泡**继续包 |
| 栏默认宽度 | SHOULD：打开 html 时若当前宽 &lt; 480，轻推到 `min(480, clampMax)`；不强制改用户已拖宽的值（可用「本会话未手动拖过」标记，或仅首次打开 html 时） |
| 窄窗浮层 | 同样铺满浮层内容区 |
| 栏「全屏」 | 沿现有 `expanded`：html iframe 继续铺满扩展后的面板 |

---

## 3. 组件设计

### 3.1 拆分渲染模式

```text
HtmlPreviewFrame
  variant?: "card" | "pane"     # 默认 card（气泡）
  card → 现 DiagramFrame + 固定高度 iframe
  pane → 无卡片壳；填满父级；源码态用等高 <pre>
```

或产物侧直接内联，不经 DiagramFrame：

- `ArtifactPreview` 在 `kind=html` 分支渲染 `HtmlPanePreview`（新小组件，与 `HtmlPreviewFrame` 共享 `prepareHtmlSrcdocWithMedia`）。

**倾向**：给 `HtmlPreviewFrame` 加 `variant="pane"`，少一个文件名；逻辑仍一处。

### 3.2 源码 / 预览

| 入口 | 行为 |
|---|---|
| pane | 状态在 `ArtifactPreview` 或 `HtmlPreviewFrame` 内；按钮放栏头旁或内容区顶一条 `h-8` 薄条 |
| 源码态 | 等高滚动 `<pre>`，可「复制」 |
| card（气泡） | 保持 DiagramFrame「源码 / 图 / 复制 / 全屏」 |

### 3.3 加载与相对图

沿用 v1：`prepareHtmlSrcdocWithMedia(source, baseDir)` → `srcDoc`。pane 在替换完成前可半透明或顶条「加载图片…」，不改高度跳动策略以外的安全管线。

### 3.4 为何不是「新 Webview 加载页面」

| 顾虑 | 说明 |
|---|---|
| 语义 | 用户要的是右侧栏铺满，Tauri 子窗是叠在系统桌面上的另一块玻璃 |
| 信任边界 | 子窗加载 `file://` 或自定义协议需新 scope；`srcdoc` + 空 sandbox 已是最小面 |
| 状态 | 关闭会话 / 换路径 / 窄窗浮层都已挂在 `uiStore.artifactPreviewPath`；子窗要另套同步 |
| 能力一份 | 预览权威仍是 `artifact_preview` + 前端沙箱；不平行造 `html_preview_window` command |

若 L3 反馈「必须外置真浏览器级缩放/打印」，优先引导已有「打开」；仍不够再单独立项，不在本 v2 偷加。

---

## 4. 里程碑

| 阶段 | 内容 | 验收 |
|---|---|---|
| **M1 铺满布局** | `variant="pane"`；ArtifactPreview html 分支；去高度帽与外层双滚 | **已实施** |
| **M2 源码切换** | pane 源码/预览 + 复制；栏头不重复下载 | **已实施** |
| **M3（可选）** | 打开 html 时软加宽 ≥480（不写 localStorage） | **已实施** |

质量门：`tsc` / 相关 `test` / `lint`；单文件 ≤700。不改 Rust CSP / capabilities。

---

## 5. 文件落点

| 路径 | 变更 |
|---|---|
| `frontend/src/components/chat/HtmlPreviewFrame.tsx` | `variant: "card" \| "pane"`；pane 铺满 |
| `frontend/src/components/chat/ArtifactPreview.tsx` | html → `variant="pane"`；body overflow 按 kind 分支 |
| `frontend/tests/ArtifactPreview.test.tsx` | 断言 pane iframe 无固定 640 帽；无内层 `diagram-frame`（或 `data-variant=pane`） |
| （可选）`useArtifactPreviewWidth.ts` | M3 默认宽 |

**不改**：`tauri.conf.json`；新建 WebviewWindow；`htmlPreview.ts` 消毒逻辑（除非布局无关 bug）。

---

## 6. 裁决记录

### 2026-12-11（v2 草案）

1. 「右侧全屏」= 产物预览栏内容区铺满，不是 OS 级第二 Webview 窗口。
2. 加载面保持 **sandbox iframe + srcdoc**；拒绝 `assetProtocol` 扩到 workspace / `file://` 主路径。
3. 气泡围栏仍用 card；仅产物栏用 pane。
4. DiagramFrame 双层壳在产物 html 路径上去掉。

### 2026-12-11（实施回填）

5. M1–M3 落地：`HtmlPreviewFrame variant="pane"`、产物栏去双滚、源码切换、打开 html 软加宽 ≥480。

---

## 7. 风险

| 风险 | 缓解 |
|---|---|
| 大 HTML 撑满后主线程卡顿 | 沿 512KiB 截断；截断条可叠在 iframe 上或源码态提示 |
| 源码/预览状态与栏全屏冲突 | 状态本地；换 path 重置为预览 |
| 用户仍喊「webview」 | 文档与 PR 写明：子帧即 WebView 沙箱；子窗为非目标 |

---

## 8. 对既有文档

| 文档 | 关系 |
|---|---|
| [`v1`](../v1/index.md) | 生成 / 相对图 / 下载权威不变；本版只改**产物栏呈现** |
| [`plan-artifact-preview/v1`](../../plan-artifact-preview/v1/index.md) | 布局挂载点不变；html kind 内容区改为铺满 |
| [`plan-md-rich-render/v2`](../../plan-md-rich-render/v2/index.md) | 沙箱硬约束不变 |

索引见 [`docs/zh/index.md`](../../index.md)。
