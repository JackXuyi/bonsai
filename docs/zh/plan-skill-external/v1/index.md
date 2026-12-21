# plan-skill-external v1 — 安装外部 Agent Skills

| 文档信息 | 内容 |
|---|---|
| 版本 | **v1** |
| 日期 | 2026-12-21 |
| 状态 | **已实施**（单测覆盖安装兼容；真机选包 / blob 链接待勾） |
| 上游 | [`spec-s5-skill`](../../specs/agent/spec-s5-skill.md)；[`plan-capability-market/v1`](../../plan-capability-market/v1/index.md)；[Agent Skills spec](https://agentskills.io/specification)；AGENTS「模型调用 / 信任边界 / 能力一份权威」 |

## 0. 结论

Bonsai 的 skill 仍是 **提示包**（D4）：不执行 `scripts/`，本地模型不挂技能。安装面补齐到能吃进通用外部包。

对照通用安装（文件夹 / zip / GitHub URL）与仓库内 `.agents/skills/*` 实测，旧链路会在这些点失败：

| 缺口 | 旧行为 | 现行为 |
|---|---|---|
| SKILL.md 体积 | 16KB 拒载；`ui-design` 25KB、`ui-ux-pro-max` 18KB 装不上 | 上限 64KB；`skill_load` 仍分段续读 |
| frontmatter | 只认单行 `name`/`description`；CRLF/BOM/`>` 折叠会坏 | 兼容引号、 `|` / `>`、忽略 `license` 等额外键 |
| 引用 | 只认 `[[ref:file.md]]`，且文件必须在 `references/` | 同时认 markdown 相对路径（`rules/one.md`） |
| 引用失败 | 缺文件 / 超 4KB / 超过 5 个 → 整包拒载 | 跳过该引用，包仍可装 |
| 目录名 | 必须已是 `[a-z0-9-]` | 导入时收成合法 id |
| 父目录 / 多技能仓库 | 找不到根上的 SKILL.md 即失败 | 仅 1 个则自动装；多个返回 `skill_multi` 列出 id |
| GitHub URL | 不认浏览器 `blob` 链接 | `blob`/`tree`/`raw`/`www.github.com` |
| zip | 不支持 | 目录导入可选 `.zip`（只取 `.md`） |

## 1. 明确不做

- 不跑 skill 自带脚本，不把 `scripts/`、二进制、数据表拷进技能目录。
- 不新增 YAML / git clone 依赖。
- 不在后台拉远端技能；联网仍只发生在用户点击。
- 不改「装≠启」、不改本地零工具、不改 skill 注入预算（每轮最多 2 份 `skill_load`）。

## 2. 落点

- 校验 / 导入：`src-tauri/src/skill/{frontmatter,refs,files}.rs`
- 远端：`src-tauri/src/skill_remote.rs`（GitHub recursive tree + 按正文点名拉 `.md`）
- UI：设置 → Skill → 添加技能（目录 / zip / 远端）

## 3. 验收

- 单测：折叠 frontmatter、CRLF、markdown 引用、>16KB 包、导入本仓库 `ui-design`、zip、多包目录、blob URL 解析。
- 真机：选 `.agents/skills/ui-design` 能装上并预览；贴 GitHub `blob` 链接能装；启用后云端对话可 `skill_load`。
