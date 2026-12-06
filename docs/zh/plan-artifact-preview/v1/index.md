# 方案：对话右侧预览产物

| 文档信息 | 内容 |
|---|---|
| 版本 | v1 |
| 日期 | 2026-12-05 |
| 状态 | **已实施**（M0–M2，2026-12-06） |
| 上游 | [`plan-task-delivery/v1`](../../plan-task-delivery/v1/index.md) M2 产物条；[`plan-chat-first-ui/v3`](../../plan-chat-first-ui/v3/index.md)；[`plan-files/v3`](../../plan-files/v3/index.md) |
| 定位约束 | Chat-first；只读预览；路径校验留在 Rust；不改执行内核 |
| 一句话 | **点产物文件名，在对话右侧只读看正文；窄窗改为右侧浮层。不做成编辑器，也不常驻工作台。** |

---

## 0. 一句话结论

产物条今天只有「打开 / 访达显示 / 再改一版」。验收一份笔记要离开对话、交给系统应用。本方案在消息流右侧加一块**按需打开的只读预览**，正文经新 command 从已授权路径读出。

这收窄 [`plan-task-delivery/v1`](../../plan-task-delivery/v1/index.md) §1.3 / §4.3 的非目标「不做右侧大结果区、不做应用内编辑器」：

| 仍不做 | 本方案做 |
|---|---|
| 常驻 IDE / 多文件工作台 | 默认关闭；一次只预览一个路径 |
| 应用内编辑、保存、覆盖写 | 只读；改文件仍走「再改一版」或系统应用 |
| 图片 / PDF / HTML 当页面渲染 | 文本与 Markdown；其余只给打开 |

---

## 1. 用户可感知的结果

1. 回合产物条、会话抽屉「产物」里，**文件名可点**。
2. 点开后，宽窗口在消息右侧露出预览；窄窗口从右侧浮出，不把 360px 最小窗挤成两栏。
3. `.md` / `.markdown` 用现有 Markdown 渲染；其它允许的文本用等宽原文。
4. 预览头保留「打开」「访达显示」「再改一版」「关闭」。
5. 打不开、读失败、密钥类、二进制，都有稳定可见文案，不静默空白。
6. 换会话关掉预览。同一路径被再次写成功时，若面板正开着该路径，刷新正文；**不**自动切到另一个新文件。

---

## 2. 布局

主窗口最小内尺寸是 `360×480`（`src-tauri/src/tray/mod.rs`）。预览不能永远占一列。

```text
宽窗 ≥ 880px                         窄窗 < 880px

┌ chrome ─────────────────────┐     ┌ chrome ──────────┐
│ 消息流            │ 预览    │     │ 消息流    ┌预览浮层│
│                   │ 380px   │     │           │      │
├ composer ─────────┴─────────┤     ├ composer ┴──────┤
```

裁决：

| 项 | 裁决 |
|---|---|
| 挂载点 | `ChatPane` 里，消息滚动区与预览并列；顶栏与 Composer 仍通栏 |
| 宽栏宽度 | `380px`，左边 `border-line`；消息栏继续 `max-w-reading`，只是可用宽度变窄 |
| 窄窗 | 右侧浮层，宽 `min(100% - 48px, 380px)`，点遮罩或关闭即收起。对齐会话抽屉的开关方式，不新造一套抽屉引擎 |
| 默认 | 关闭。不因写成功自动弹出 |
| 滚动 | 预览自滚，不带动消息流 |

视觉沿用对话页现有 token（`bg` / `card` / `line` / `ink` / `muted`），Tailwind 写在组件上。`.md` 若只在 `.bubble` 下有样式，为 `.artifact-preview .md` 补同等规则，不改气泡。

---

## 3. 数据与信任边界

产物清单仍是 `tool_calls` 投影，**不**新表，**不**把正文放进审计。

新 command：`artifact_preview { path }`。

```rust
pub struct ArtifactPreview {
    pub path: String,
    pub name: String,
    pub kind: String,          // "markdown" | "text" | "unsupported"
    pub text: Option<String>,
    pub truncated: bool,
    pub bytes: u64,
}
```

读取步骤（全部在 Rust，前端只传产物条上已有的路径）：

1. `resolve_openable`（与 `artifact_open` / `artifact_reveal` 同一函数）：空路径、相对路径拼到应用 `workspace/`、必须落在工作区 / memory / 用户 roots，否则 `artifact_outside`。
2. 不存在 → `artifact_not_found`。目录 → `artifact_is_dir`。
3. 文件名以 `.env` 开头，或扩展名属于 `SENSITIVE_EXTENSIONS` → `artifact_sensitive`，**不返回正文**（WebView 不可信，密钥不得下发）。
4. 扩展名不在 `TEXT_EXTENSIONS`（含 pdf、图片、无扩展名以外的二进制）→ `kind = "unsupported"`，`text = None`，带 `bytes`。UI 只提供打开。
5. 文本：先看大小。超过 **64 KiB** 只读前 64 KiB，`truncated = true`。UTF-8 有损解码可以，不因此失败。
6. `.md` / `.markdown` → `kind = "markdown"`，其余文本扩展名 → `kind = "text"`。

明确不走 `fs_read`。那是模型工具：分页、大纲、`【untrusted】` 包装。预览是人看的直读，权限语义跟「打开」一致，避免两套路径规则。

前端渲染：

| kind | 呈现 |
|---|---|
| `markdown` | 现有 `MarkdownText`（`react-markdown` + `remark-gfm`）。**不**加 `rehype-raw` |
| `text` | `<pre>` 原文。`html` / `svg` / `xml` 也走这里，不当 DOM 插入 |
| `unsupported` | 「这个文件不在应用里预览」+ 打开 / 访达 |
| 错误 | `StatePanel` 或预览内一行错误；文案取冒号后的稳定中文（沿 `artifactErrText`） |

截断时在正文下写「只显示开头，完整文件请打开」。

日志不打正文。

---

## 4. 前端状态与入口

`uiStore` 增加 `artifactPreviewPath: string | null`，**不** persist。

| 动作 | 结果 |
|---|---|
| 点产物文件名 | `setArtifactPreviewPath(path)` |
| 再点同一文件名 | 保持打开，并让预览重新拉取（当作刷新） |
| 关闭 / 点窄窗遮罩 | 置 `null` |
| `currentId` 变化 | 置 `null` |
| 面板已开且该路径再次出现在新的成功写产物里 | 同一组件因列表刷新重新 `invoke`；路径没变也要能重新读。实现上预览请求带一个递增 `reload` 计数，写成功后的产物条挂载时若路径相同则 `+1` |

「再改一版」继续 `setComposerPrefill`，预览头与产物条各留一颗，不新做编辑器。

`commands.ts` 增加 `artifactPreview`。叶子组件不裸 `invoke`。

涉及文件：

| 文件 | 改动 |
|---|---|
| `src-tauri/src/artifacts.rs` | `ArtifactPreview` + `artifact_preview`；`lib.rs` 注册 |
| `frontend/src/lib/commands.ts` / `types` | 封装与类型 |
| `frontend/src/lib/stores/uiStore.ts` | `artifactPreviewPath` |
| `frontend/src/components/chat/ArtifactPreview.tsx` | 新面板（加载 / 错误 / 三种 kind） |
| `frontend/src/components/chat/ChatPane.tsx` | 宽栏并列 / 窄窗浮层 |
| `ArtifactBar.tsx` / `SessionArtifacts.tsx` | 文件名改为按钮 |

`artifacts.rs` 现约 490 行。预览逻辑加单测后若会超过 700 行，把预览读取与其测试拆到同层 `src-tauri/src/artifacts/preview.rs`（`artifacts.rs` 改为 `artifacts/mod.rs`），不另起抽象层。

---

## 5. 里程碑

| 里程碑 | 交付 | 验收 |
|---|---|---|
| **M0** | `artifact_preview` + 单测 | 工作区内 md 返回正文；区外路径拒绝；`.env` / `.pem` 无正文；超 64 KiB 截断；pdf 为 `unsupported` |
| **M1** | 右侧预览 + 产物条文件名入口 | 点文件名看到 Markdown；失败可见；关闭与换会话清空；窄窗是浮层 |
| **M2** | 会话抽屉同一入口；同路径再写后刷新 | 抽屉点文件名打开同一面板；改完再写，打开中的预览更新 |

M0 → M1 → M2。M1 即可用；M2 是同一面板的第二入口，不新做第二种预览。

---

## 6. 测试

Rust（M0）：

- 相对路径落在 `workspace/` 可读
- `../` 与 roots 外绝对路径 → `artifact_outside`
- `.env`、`.pem` → `artifact_sensitive`，响应体无文件内容
- 不存在 → `artifact_not_found`
- 超过 64 KiB 的 txt → `truncated = true` 且 `text` 长度有上限
- `.pdf` / `.png` → `kind = unsupported` 且 `text` 为空

前端（M1 / M2）：

- 点产物文件名出现 `data-testid="artifact-preview"`，Markdown 标记被渲染成节点而不是原文 `**`
- command 拒绝时预览内可见错误，消息流仍在
- `unsupported` 不渲染正文，仍有「打开」
- 换 `currentId` 后面板卸载
- 视口宽度用 class / matchMedia 断言：宽为并列栏，窄为浮层（jsdom 下断言结构，不依赖真实像素）

发版前 L3：云端写一份 `notes/*.md`，点文件名在右侧看到正文，再点「打开」仍进系统应用。不在本方案里改 L3 清单正文；实施 PR 里补一句。

---

## 7. 明确不做

- 应用内编辑、自动保存、diff
- 预览目录树、多标签、常驻「结果区」
- 图片画廊、PDF 文本层、HTML/SVG 实渲染
- 放宽 CSP、asset scope，或把工作区目录暴露成 WebView 可直接 `fetch` 的 origin
- 本地对话挂 `tools[]`；预览不经过模型
