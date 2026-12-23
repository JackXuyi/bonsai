# plan-wechat-sidecar v1 — 微信只读：不进 core，外置 MCP

| 文档信息 | 内容 |
|---|---|
| 版本 | **v1**（2026-12-13 修订） |
| 状态 | **裁决：不内置工具**；用户经设置 · MCP 接入社区只读服务 |
| 上游 | 个人号无官方 API；[`AGENTS.md`](../../../../AGENTS.md)；[`plan-task-delivery`](../../plan-task-delivery/v1/index.md) IM 遥控非目标 |

---

## 0. 裁决

1. **bonsai core 不挂** `wechat_search` / 不解密 / 不打包 sidecar。  
2. 需要读微信时：用户自装**社区 MCP**，在设置 · MCP 里 stdio/http 接入（与 filesystem 等相同路径）。  
3. **不发消息、不遥控微信**（与 task-delivery 非目标一致）。  
4. 曾草案的仓库内薄代理 `mcp/wechat-reader` **已废弃删除**（能力远弱于下表社区项，且重复维护契约无收益）。

---

## 1. 网上工具 vs 已删薄代理（对比）

| 项目 | 平台 | 取数方式 | MCP 能力概要 | 相对薄代理 |
|---|---|---|---|---|
| [cocohahaha/wechat-local-mcp](https://github.com/cocohahaha/wechat-local-mcp) | **macOS + Win** | 本机库解密快照 + 可选窗口 OCR | `wechat_status/sync/list_chats/read_chat/search_messages/find_todos` + 媒体导出；增量同步、分页 | **推荐（Mac 主路径）**：一体 MCP，工具面完整 |
| [hetiankong/wechat-local-agent-mcp](https://github.com/hetiankong/wechat-local-agent-mcp) | **macOS AS** | 本地只读；影子微信抓钥（SIP 可开） | `sessions/search/timeline/read_chat_*` + 可选 OCR/转写；**仅 stdio** | 本地优先、边界文案清晰 |
| [LightYourJourney/agent-wechat](https://github.com/LightYourJourney/agent-wechat) | macOS 4.1.x | 密钥 bootstrap + 实时/全量导出 + FTS | 近期读、全量导出、检索、可选语义 | 重导出/分析；合规风险自担（文中提及 chatlog 删库） |
| [Potato-Hub-Liu/wechat-mcp](https://github.com/Potato-Hub-Liu/wechat-mcp) 等 | **Windows** | 进程取钥 + 解密缓存 | `list_contacts/sessions/get_messages/export` | Win 专用；bonsai 当前主战场是 Mac |
| [RungePei/wechat-mcp](https://github.com/RungePei/wechat-mcp) | Windows | **UI 自动化**（可发消息） | 读历史 + **发送** | **不接入**（发送/遥控越界） |
| chatlog-bot 系 HTTP+MCP | 多 | 外置解密 + `:5030` API | HTTP/SSE MCP；需自备密钥工具 | 与旧 chatlog 同源生态；上游 sjzar/chatlog 已函件删库 |
| ~~本仓 `mcp/wechat-reader`~~ | — | 仅 HTTP 代理 | 4 个转发工具，**无解密** | **已删**：无密钥层、无同步、无媒体、跟微信版本无关却也无价值 |

薄代理唯一优点是「零逆向代码进仓」；但用户仍须自备 sidecar，不如直接用**自带解密+MCP**的社区项目，少一层。

---

## 2. 推荐接入（bonsai）

在 **设置 → MCP → 市场**，种子目录已收录一键安装项（`uvx` + git，落库后默认停用）：

| 市场 id | 对应上游 | 说明 |
|---|---|---|
| `mcp.wechat-local` | [cocohahaha/wechat-local-mcp](https://github.com/cocohahaha/wechat-local-mcp) | **首选**：Mac/Win 只读；安装后仍须按其 README 完成密钥 |
| `mcp.wechat-local-agent` | [hetiankong/wechat-local-agent-mcp](https://github.com/hetiankong/wechat-local-agent-mcp) | macOS AS 工作流；安装后还须 bootstrap |

| 场景 | 建议 |
|---|---|
| Mac 日常只读聊天/搜索 | 市场装 `微信本地聊天（只读）`；或 Agent 变体 |
| 只要已解密 SQLite 备份 | [LAIJiangFeng/WeChat-MCP](https://github.com/LAIJiangFeng/WeChat-MCP) 一类「只读明文库」MCP（未进种子） |
| 需要发消息 / 控窗口（如 BiboyQG WeChat-MCP） | **不要配进 bonsai** |

隐私：MCP 工具结果会进云端对话上下文（若开云端模型）——与现有 MCP 相同；应告知用户含他人消息。

---

## 3. 非目标

内置工具、打包解密/Frida、默认感知采集微信、IM 遥控、企业微信会话存档（另案）。
