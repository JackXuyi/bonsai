# plan-skill-slash v1 — Composer `/` 显式引入 Skill

| 文档信息 | 内容 |
|---|---|
| 版本 | **v1** |
| 日期 | 2026-11-26 |
| 状态 | **已实施**（M0–M2；Q1–Q5 按推荐默认） |
| 上游 | [`spec-s5-skill`](../../specs/agent/spec-s5-skill.md)；[`plan-agent-mcp-skill`](../../plan-agent-mcp-skill.md)；[`plan-chat-first-ui/v3`](../../plan-chat-first-ui/v3/index.md)；[`plan-skill-auto-extract`](../../plan-skill-auto-extract.md)；AGENTS「模型调用 / 能力一份权威 / 信任边界」 |
| 定位约束 | 本地零 `tools[]`、本地**不**注入 skill；skill 仍 prompt-only（D4）；能力不平行实现；前端不可信；`SIMULTANEOUS_SKILLS = 2` 不放宽 |
| 一句话 | 输入框打 `/` 弹出 skill 列表 → 选中成 chip → 本轮以结构化 `pinned_skill_ids` 交给 Rust **优先/独占**注入，不靠从正文解析 |

---

## 0. 一句话结论

用户在 Composer 用 **`/`** 点名本轮要用的 skill（最多 2 个）。前端只做 UX；**权威选择在 Rust**：校验 id、拒 engine 包、拒非法包，再改 `SkillProvider` 装包顺序。正文保持干净自然语言；**不**把 `/foo` 留给模型当协议。

---

## 1. 现状锚点（实测）

| 现状 | 位置 | 对方案的约束 |
|---|---|---|
| Composer 纯 textarea，无 slash / mention / chip | `frontend/src/components/chat/Composer.tsx` | 需新增 picker + chip 槽；样式落 `chat.css` |
| 发送只传 `userText` + `sessionId` | `dialogue_chat_stream` / `useChat` / `commands.ts` | 要加可选 `pinnedSkillIds`（camelCase IPC） |
| 启用包整表进 kit；`skill_section` 按 catalog **名字序**截前 2 | `build_agent_kit` + `cloud_loop::skill_section` | 多启用时用户无法指定哪两个进 prompt → 本方案要解的痛点 |
| skill **仅**在 `cloud_tool_loop` 拼进 system；本地分支不调 `skill_section` | `dialogue/turn.rs` / `cloud_loop.rs` | `/` 引入在本地无效果；UI 须明示或拦截 |
| `SIMULTANEOUS_SKILLS = 2`；engine 包（日/周总结）不进通用 skill 段 | `skill.rs` | picker 排除 engine；选中上限 2 |
| `skill_list` 已返回 id/name/description/enabled/valid | `skill_cmds.rs` | 列表数据复用，不新命令 |
| 信任边界：路径/id 须在 Rust enforce | AGENTS §1 | **禁止**只信前端解析正文里的 `/id` |

### 1.1 用户痛点

1. 启用了多个 skill 时，实际注入的是名字序前 2，不可控。  
2. 临时想用某个未长期启用的包，只能先去设置页启用，污染全局。  
3. 自然语言「用某某技能」不可靠——模型可能不提、管线也不按名字筛包。

---

## 2. 目标与非目标

### 2.1 目标

| # | 目标 | 验收直觉 |
|---|---|---|
| G1 | Composer 输入 `/`（行首或空白后）打开 skill 菜单，可键盘上下/回车/Esc | 与常见 slash UX 一致 |
| G2 | 选中后以 **chip** 钉在输入区（非塞进 textarea 协议串） | 发送正文无 `/skill-id` 噪音 |
| G3 | 本轮云端对话 **必定**把 pin 的包注入 skill 段（在预算内） | trace / `tool=skill:…` 与所选一致 |
| G4 | Rust 校验：仅磁盘上 valid、非 engine 的 id；超额截断；非法 id 丢弃并日志 | 伪造 id 不能注入 |
| G5 | 本地模式：不注入；UI 提示「技能仅云端可用」 | 不违反 AGENTS 模型约束 |

### 2.2 非目标

- 不做通用 slash 命令框架（`/clear`、`/model`…）——本期 **只** skill。  
- 不放宽 `SIMULTANEOUS_SKILLS`；不把 skill 写入 `tools[]`。  
- 不在本地路径复活 skill 注入。  
- 不从用户正文正则抠 `/id` 作为权威源（可做展示兼容，见 Q3）。  
- 不改设置页启停语义；pin **默认不写** `skill_enabled`（见 Q1）。  
- 不做远端搜索安装；picker 只列本机已扫描包。

---

## 3. 产品形态

### 3.1 交互

```
┌─ composer-dock ─────────────────────────────────────┐
│  [chip: GMP 助手 ×] [chip: 周报写法 ×]               │  ← 最多 2
│  ┌───────────────────────────────────────────────┐  │
│  │ /gmp█                                         │  │
│  └───────────────────────────────────────────────┘  │
│     ┌─ SkillSlashMenu ─────────────────────────┐   │
│     │  GMP 助手          洁净区问答…            │   │
│     │  gmp-audit         …                      │   │
│     └───────────────────────────────────────────┘   │
│                              [ModelChip] [发送]      │
└─────────────────────────────────────────────────────┘
```

| 行为 | 规则 |
|---|---|
| 触发 | 光标前为行首或空白，再键入 `/`；或已打开时继续输入过滤 |
| 过滤 | 对 `id` / `name` / `description` 子串匹配（大小写不敏感） |
| 选择 | 鼠标点或 ↑↓ + Enter；选中后删掉当前 `/query` 片段，追加 chip |
| 上限 | 已选 2 个时菜单项禁用并 toast「本轮最多 2 个技能」 |
| 取消 | Esc / 退格删光 query / 点击外部 |
| 发送 | `userText` = 去掉触发片段后的正文；`pinnedSkillIds` = chip id 列表 |
| 空正文 + 仅 chip | **允许发送**（等价「按该技能处理」）；placeholder 可提示补一句 |
| 本地 provider | 有 chip 点发送 → toast，不发起；或允许发但 Rust 忽略 pin（推荐前者，见 Q2） |

### 3.2 气泡呈现（SHOULD）

- User 气泡右上或正文下展示只读 skill 小标（与 chip 同文案），**不**把协议写进落库 `dialogue` 正文。  
- 若需可追溯：trace / `tool_calls` 已有 `skill` + name；可选在 `prompt_trace` 加 `pinned:id1,id2`。

### 3.3 候选集

| 入选 | 排除 |
|---|---|
| `skill_list` 中 `valid === true` 且非 `ENGINE_PACK_IDS` | 校验失败包、日/周总结 engine 包 |
| 含未启用的 valid 包（one-shot，Q1 推荐） | `autoExtracted` 草稿若 valid 也可选（仍不自动永久启用） |

列表在 Composer 挂载或首次 `/` 时 `skillList()` 一次，发送前可弱刷新；不新增 IPC。

---

## 4. 架构

### 4.1 数据流

```text
Composer (/ → menu → chips)
    → useChat.beginTurn(text, { pinnedSkillIds })
    → dialogueChatStream(userText, sessionId, onDelta, pinnedSkillIds?)
    → dialogue_chat_stream(..., pinned_skill_ids: Option<Vec<String>>)
    → build_agent_kit(..., pinned: &[String])   // 装包权威
    → cloud_tool_loop → skill_section(kit)      // ≤2 注入不变
```

本地：`tool_client() == None` 时 **不**调用 `skill_section`（现状保留）；pin 参数可在 command 入口直接丢弃并 `rec.simple("skill_pin_ignored", …)`。

### 4.2 装包策略（权威）

在 `build_agent_kit`（或抽出的 `skill::packs_for_turn`）中：

```text
若 pinned 非空：
  1. 规范化：去重、保序、截断至 SIMULTANEOUS_SKILLS
  2. 对每个 id：load_skill(skills_dir/id)；失败 / engine / injection → 跳过 + trace
  3. SkillProvider { packs: 仅上述成功包 }   // 本轮独占，不混入其它 enabled
否则：
  保持现状：enabled ∩ scan，排除 engine
```

**推荐「有 pin 则独占」**：用户点名即预期；避免「点了 A 却因名字序还掺进 B」。无 pin 时行为与今天完全一致。

### 4.3 信任边界

| 层 | 职责 |
|---|---|
| 前端 | 过滤 UX、chip 上限、本地拦截；**不算**安全 |
| Rust command | 校验 `pinned_skill_ids`：类型、长度 ≤2、字符集（与 skill-id `[a-z0-9-]` 一致）、路径不越出 `skills_dir` |
| `load_skill` | 既有大小/黑名单校验 |
| 落库正文 | 只存用户自然语言；pin 不进 `dialogue` 文本 |

### 4.4 与「启用」的关系

- **设置页启用** = 无 pin 时的默认候选池（现状）。  
- **`/` pin** = 本轮覆盖装包（推荐 one-shot，不写 settings）。  
- auto skill 的 `record_skill_use`：pin 注入的 auto 包同样 +1（复用现钩子）。

---

## 5. 接口与文件改动面

### 5.1 IPC

```rust
// dialogue_chat / dialogue_chat_stream 增参（可选，缺省 = 无 pin）
pinned_skill_ids: Option<Vec<String>>,
```

前端 `dialogueChatStream(userText, sessionId, onDelta, pinnedSkillIds?: string[])`。  
`dialogue_chat`（非流式）同样带上，避免双路径漂移。

### 5.2 Rust

| 文件 | 改动 |
|---|---|
| `dialogue/commands.rs` | 接参，传入 kit 构建 |
| `mcp_admin/runtime.rs` `build_agent_kit` | 增 `pinned: &[String]`；分支装包 |
| `skill.rs` | 可选 `packs_for_turn(root, enabled, pinned) -> Vec<SkillPack>` 单测友好 |
| `cloud_loop.rs` | 原则上不动 `skill_section`；可选 trace 标明 pinned |
| `dialogue/tests.rs` / `mcp_admin/tests.rs` | pin 优先、非法丢弃、上限、本地忽略 |

### 5.3 前端

| 文件 | 改动 |
|---|---|
| `Composer.tsx` | slash 检测、菜单、chip 状态；`onSend(text, meta)` |
| 新：`SkillSlashMenu.tsx`（`components/chat/`） | 列表 + a11y listbox |
| 新：`useSkillSlash.ts` 或 `lib/skillSlash.ts` | 触发检测 / 过滤纯函数（易测） |
| `useChat.ts` / `commands.ts` | 透传 `pinnedSkillIds` |
| `chatStore` / `MessageBubble` | SHOULD：气泡展示 pin 标签（可用 message 可选字段，不落库也可会话内） |
| `chat.css` | menu / chip，贴合现有 composer 视觉 |
| `frontend/tests/` | slash 触发、过滤、上限 2、发送 payload |

**行数**：`Composer.tsx` 已紧凑；菜单与解析逻辑 **MUST** 拆文件，避免顶 §12 700 行。

### 5.4 SCHEMA

不 bump。无新表；不新 settings 键（除非 Q5 要「记住最近 pin」——本期不做）。

---

## 6. 分期

| 期 | 交付 | 门禁 |
|---|---|---|
| **M0** | `packs_for_turn` + `build_agent_kit` pin 分支 + Rust 单测 | `cargo test` 相关；`pnpm check` |
| **M1** | Composer `/` 菜单 + chip + IPC 透传；云端真注入 | `tsc`；vitest slash/Composer；手测云端 |
| **M2** | 气泡标签 + trace `pinned:`；本地拦截文案打磨 | 前端测 + 真机清单勾选 |

建议默认一次做完 **M0+M1**；M2 可同 PR 或紧随。

---

## 7. 待裁决（推荐默认）

| # | 问题 | 推荐 | 备选 |
|---|---|---|---|
| **Q1** | pin 未启用的包？ | **允许 one-shot**（不写 `skill_enabled`） | 仅 enabled；选未启用则引导设置页 |
| **Q2** | 本地有 chip 时？ | **阻止发送 + toast** | 发送但 Rust 忽略 pin |
| **Q3** | 正文里手打 `/id`？ | **不解析为权威**；仅 UI 触发器 | 发送前扫描并升格为 pin（易误伤） |
| **Q4** | 有 pin 时其它 enabled？ | **本轮独占 pin** | pin 优先占位，余量补 enabled |
| **Q5** | 空正文仅 chip？ | **允许发送** | 要求至少 1 字正文 |

---

## 8. 测试与验收

### 8.1 单测（MUST）

1. `pinned=[b,a]` 且 enabled 含其它包 → kit skill 段仅 b、a（序保留），第三人不出现。  
2. `pinned` 含 engine id / 非法 / 不存在 → 跳过，不 panic。  
3. `pinned` 3 个 → 只取前 2。  
4. `pinned=[]` / `None` → 与今日 enabled 行为一致。  
5. 前端：`/` 触发、非空白后的 `/` 不触发、过滤、第 3 个选不中。  
6. IPC payload 含 `pinnedSkillIds`（commands 测）。

### 8.2 真机

1. 云端：启用 3 个 skill，`/ ` 点名第 3 个 → 回复风格/知识对齐该包；组合栏/tool 标为对应 skill。  
2. 未启用包 one-shot（若 Q1 采纳）→ 生效且设置页仍为关。  
3. 本地 + chip → 不发或明确提示。  
4. 危机句 + pin → 仍先危机拦截，skill 不改变危机行为。

---

## 9. 风险

| 风险 | 缓解 |
|---|---|
| 用户以为本地也能用 skill | Q2 硬提示；ModelChip 旁文案可选 |
| chip 与「设置启用」两套心智 | 设置文案一句：「对话里用 / 可临时调用，不必先启用」 |
| Composer 变复杂挡 ChatPet / 授权条 | chip 行高度受限；menu 向上弹出，避让 dock |
| 只改 stream 忘了非流式 | 两 command 同参；测至少一条非 stream 或删废 API 时文档注明 |

---

## 10. 变更记录

| 版本 | 日期 | 说明 |
|---|---|---|
| v1 | 2026-11-26 | 初稿；同日按推荐默认落地 M0–M2 |

---

## 11. 落地记录（2026-11-26）

| 项 | 位置 |
|---|---|
| 装包权威 | `src-tauri/src/skill_pin.rs`（`packs_for_turn`） |
| kit | `mcp_admin/runtime.rs` `build_agent_kit(..., pinned)`；本地丢弃 pin |
| 注入序 | `cloud_util::skill_section` → `kit.skill_descriptors()`（保 pin 序） |
| IPC | `dialogue_chat` / `dialogue_chat_stream` + `pinned_skill_ids` |
| UI | `Composer` + `SkillSlashMenu` + `useComposerSkillSlash` + `lib/skillSlash.ts` |
| 气泡 | `ChatMessage.pinnedSkills` + `MessageBubble` 标签 |

**门禁**：`cargo test --lib skill_pin::` / `pinned_skills_override`；`pnpm check`；`tsc --noEmit`；vitest `skillSlash` / `commands`。
