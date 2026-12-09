# 方案：应用升级（GitHub Releases）

| 文档信息 | 内容 |
|---|---|
| 版本 | v1 |
| 日期 | 2026-12-09 |
| 状态 | **已实施**（T0–T3 代码合入；发版需配置 `TAURI_SIGNING_PRIVATE_KEY` secret） |
| 上游 | [`roadmap-agent-capabilities`](../../roadmap-agent-capabilities.md) P2-6 打包发布延伸；现有 `.github/workflows/release.yml` |
| 一句话 | **用官方 Tauri Updater + GitHub Releases 的 `latest.json` 做签名校验升级；检查/下载全走 Rust，前端只做 UX** |

---

## 0. 现状

| 项 | 现状 |
|---|---|
| App 版本 | `0.2.0`（`tauri.conf.json` / `Cargo.toml` / 根与前端 `package.json` 四处同步） |
| Updater 插件 | **未接入**；`uploadUpdaterJson: false` |
| 发版 | tag `v*` → macOS dmg + Windows nsis；无 Linux |
| 签名 | **无** Apple/Windows 代码签名；**无** Tauri updater 签名密钥 |
| UI | 设置无「关于 / 版本 / 检查更新」；运维区可挂载 |
| CSP | 生产 `connect-src` 仅 `ipc:` → WebView **不能**直连 GitHub |
| 包体积 | 含 Ollama sidecar + runtime，更新包偏大 |

---

## 1. 目标与非目标

### 目标（v1）

1. 用户可在设置中查看当前版本，并**显式**检查更新。
2. 有新版本时展示版本号与 release notes 摘要，确认后下载并安装，完成后重启。
3. 更新元数据与安装包均来自 **GitHub Releases**（`JackXuyi/bonsai`）。
4. 安装前 **MUST** 校验 Tauri updater 签名；密钥不进仓库、不进前端。
5. 检查与下载走 Rust / 官方插件；**不**放宽生产 CSP 给前端 `fetch` GitHub。

### 非目标（v1 不做）

- 静默后台自动升级（无提示安装）。
- 自建更新服务器 / CDN（可后续加 endpoint 兜底）。
- Linux 分发与更新。
- Apple Developer ID 公证、Windows Authenticode（与 updater 签名正交；另立项）。
- 差分包 / 只更前端资源（整包替换）。
- 模型权重随 App 升级（本地模型仍走既有下载路径）。

---

## 2. 方案比选

| 方案 | 做法 | 利 | 弊 | 裁决 |
|---|---|---|---|---|
| **A. 官方 updater + GitHub `latest.json`** | `tauri-plugin-updater`；endpoint 指向 Releases 上的静态 JSON；CI 打开 `uploadUpdaterJson` | 与 Tauri 2 官方路径一致；签名强制；CI 已有钩子 | 需维护签名密钥；整包大 | **采用** |
| B. 自研：Rust 调 GitHub API + 打开下载页 | `ureq`/`reqwest` 拉 release，浏览器下 dmg/nsis | 无 updater 签名链路 | 用户手动装；无原地升级；易绕开校验 | 仅作 A 失败时的降级文案（「打开 Releases 页」） |
| C. 自建动态更新服务 | 自有 HTTPS 返回 200/204 | 可灰度/回滚策略 | 运维成本；违背「直接用 GitHub 数据」优先 | 不做 |

**结论：方案 A。** 「直接调用 GitHub 上的数据」落地为：endpoint =  
`https://github.com/JackXuyi/bonsai/releases/latest/download/latest.json`  
（由 `tauri-action` 在发版时生成并上传，内含各平台 `url` + `signature`）。

---

## 3. 裁决

| # | 裁决 |
|---|---|
| D1 | 使用 `tauri-plugin-updater` + `@tauri-apps/plugin-updater`；**禁止**前端直连 `api.github.com` / CDN |
| D2 | Endpoint 仅 GitHub Releases 静态 `latest.json`；TLS 强制；不设 `dangerousInsecureTransportProtocol` |
| D3 | Updater 签名 **不可关闭**：本地生成密钥对；**公钥**写入 `tauri.conf.json`；**私钥**仅 GitHub Actions secret（`TAURI_SIGNING_PRIVATE_KEY` [+ password]） |
| D4 | `bundle.createUpdaterArtifacts: true`；CI `uploadUpdaterJson: true` |
| D5 | **检查更新默认手动**（设置 → 运维 → 关于/更新卡片）；启动时自动检查为 **opt-in**（默认关），避免隐式网络 |
| D6 | 下载/安装期间 UI 显示进度；可取消检查；安装确认后不可半安装悬挂——失败可诊断、可重试 |
| D7 | Capability 最小授权：仅 updater 检查/下载/安装所需权限；窗口仍限 `main` |
| D8 | 版本展示用 `@tauri-apps/api/app` 的 `getVersion()`（与 `tauri.conf.json` 一致）；四处 bump 仍是发版纪律 |
| D9 | 无可用更新 / 网络失败 / 签名失败：用户可见稳定文案 + 可选「在浏览器打开 Releases」降级（不自动下载未签名包） |
| D10 | 放宽 CSP **不**作为本功能路径；若未来误加 `connect-src` 到 github，PR **MUST** 说明攻击面（本方案不应触发） |

---

## 4. 架构

```text
[设置 · 运维 · UpdateCard]
        │  JS: check() / downloadAndInstall() / 进度事件
        ▼
[@tauri-apps/plugin-updater] ──IPC──► [tauri-plugin-updater · Rust]
                                              │ HTTPS
                                              ▼
                         GitHub Releases: latest.json
                                              │
                         platforms[darwin-aarch64|windows-x86_64].url
                                              │
                         下载 .app.tar.gz / nsis + 校验 .sig
                                              │
                         安装 → relaunch / restart
```

信任边界：

- WebView 不可信：只触发「检查 / 确认安装」；URL、签名校验、写盘均在 Rust 插件内。
- 公钥在包内；私钥永不下发、不进日志。
- 更新流量是用户显式 opt-in 的出站网络，不算云端对话 opt-in，但 **MUST** 可感知、默认可关（自动检查）。

---

## 5. 配置草稿

### 5.1 `tauri.conf.json`（增量）

```json
{
  "bundle": {
    "createUpdaterArtifacts": true
  },
  "plugins": {
    "updater": {
      "pubkey": "<TAURI_UPDATER_PUBLIC_KEY>",
      "endpoints": [
        "https://github.com/JackXuyi/bonsai/releases/latest/download/latest.json"
      ],
      "windows": {
        "installMode": "passive"
      }
    }
  }
}
```

### 5.2 Capabilities

在 `capabilities/default.json` 增加 updater 官方权限集（以 `pnpm tauri add updater` / 插件文档生成的 `updater:default` 或细粒度 allow 列表为准），不扩大 fs/http scope。

### 5.3 Release workflow

- `uploadUpdaterJson: true`
- env：`TAURI_SIGNING_PRIVATE_KEY`、`TAURI_SIGNING_PRIVATE_KEY_PASSWORD`（若有）
- `releaseBody` 改为随 `github.ref_name` 动态，去掉写死的 `v0.2.0` 文案
- 产物期望：既有 dmg/nsis + `*.sig` + `latest.json`（及 macOS `.app.tar.gz` 等 updater 产物）

### 5.4 依赖

| 侧 | 包 |
|---|---|
| Rust | `tauri-plugin-updater`（desktop target） |
| 前端 | `@tauri-apps/plugin-updater`；重启用 `@tauri-apps/plugin-process`（若尚未引入） |
| MSRV | 以插件声明为准；必要时上调 `Cargo.toml` `rust-version` 与 CI toolchain |

---

## 6. UI / UX

挂载点：设置 → **运维 (`ops`)** 顶部新分区「关于与更新」（勿塞进诊断语义）。

卡片内容：

| 元素 | 行为 |
|---|---|
| 当前版本 | `getVersion()` |
| 「检查更新」 | 触发 `check()`；loading；失败可诊断 |
| 有更新 | 展示远端版本、notes 摘要、包大小（若事件提供）；主按钮「下载并安装」 |
| 下载中 | 进度条；**SHOULD** 保留取消（若插件/封装支持）；禁止 silent hang |
| 安装完成 | 提示将重启 → `relaunch` |
| 已是最新 | 短文案「已是最新版本」 |
| 自动检查 | 开关，默认关；开启后启动后异步检查一次（不自动安装） |
| 降级 | 「在浏览器打开发布页」→ 系统打开 Releases URL |

无障碍：按钮可键盘聚焦；失败有明确文案，不吞错。

---

## 7. 隐私与安全

| 约束 | 落地 |
|---|---|
| Local-first | 默认不联网查更新；手动或 opt-in 自动检查 |
| 无静默遥测 | 不上传设备指纹以外的业务数据；仅标准 HTTPS GET 更新元数据与包 |
| 签名 | 校验失败则拒绝安装 |
| 密钥 | 私钥仅 CI secret；公钥可公开 |
| CSP | 不放宽；网络在 Rust |
| 攻击面 PR 说明 | 新增 updater capability + 出站 GitHub；本功能本身不改 CSP |

与代码签名关系：

- **Tauri updater 签名**：保证「包来自持有私钥的发版流水线」。
- **Apple/Windows 代码签名**：保证 OS 信任安装；缺失时用户可能仍遇 Gatekeeper/SmartScreen，但不阻塞 updater 协议本身。建议后续单独跟进公证。

---

## 8. 实施分期

| 阶段 | 内容 | 验收 |
|---|---|---|
| **T0 密钥与 CI** | 生成密钥；配置 secrets；`createUpdaterArtifacts` + `uploadUpdaterJson`；打预发布 tag 验证 `latest.json` 与 `.sig` 齐全 | Release 资产完整 |
| **T1 插件接入** | Cargo/前端依赖、`lib.rs` 注册、capability、endpoint/pubkey | 开发机构建通过；`pnpm check` / 前端 tsc |
| **T2 UI** | `UpdateCard`：版本、检查、进度、确认安装、重启；封装走 `src/lib/` | 单测 + 手动：最新/有更新/断网 |
| **T3 可选自动检查** | 设置项 persist（zustand）；启动后后台 check，仅通知不安装 | 默认关；开启后有横幅/卡片提示 |
| **T4 文档与 L3** | 本方案标已实施；L3 清单加「检查更新」项；发版 runbook 写密钥轮换注意 | L3 勾选 |

建议合并顺序：T0 可先合 CI（不影响现网用户）→ T1+T2 产品功能 → T3 增强。

---

## 9. 风险与缓解

| 风险 | 影响 | 缓解 |
|---|---|---|
| 私钥丢失 | 无法向已装用户继续推送签名更新 | 离线备份；轮换需发「带新公钥」的过渡版或要求重装 |
| 包体过大（含 sidecar） | 下载慢、失败率高 | 进度可见；失败可重试；长期评估 runtime 裁剪（roadmap 已记） |
| 仅 Apple Silicon / Win x64 | 其它 arch 无 platform 键 | `latest.json` 只含已构建平台；缺平台时提示手动 Releases |
| 未公证 | macOS 首次仍可能拦截 | 文案引导；跟进 Developer ID |
| GitHub 限流 / 不可达 | 检查失败 | 稳定错误码 + 打开浏览器降级 |
| 升级中断 | 半更新 | 依赖官方安装事务；失败保持旧版可启动 |

---

## 10. 测试计划

| 层级 | 项 |
|---|---|
| 单测 | UpdateCard 状态机（idle / checking / available / downloading / error / up-to-date）；自动检查开关默认 false |
| 集成（尽量） | mock endpoint JSON 形状；签名失败路径（若可注入危险测试密钥仅限 CI fixture） |
| 真机 L3 | 旧版装机 → 发更高版本 draft/prerelease 或私有验证 endpoint → 检查 → 下载 → 重启后版本号变化；断网检查失败可见 |

---

## 11. 关键文件（实施时）

| 路径 | 变更 |
|---|---|
| `src-tauri/Cargo.toml` | `tauri-plugin-updater` |
| `src-tauri/tauri.conf.json` | `createUpdaterArtifacts`、`plugins.updater` |
| `src-tauri/capabilities/default.json` | updater 权限 |
| `src-tauri/src/lib.rs` | `.plugin(updater…)` |
| `frontend/package.json` | plugin-updater / process |
| `frontend/src/components/settings/UpdateCard.tsx`（新） | UI |
| `frontend/src/components/settings/SettingsSectionView.tsx` | 挂载 |
| `frontend/src/lib/` | 薄封装（若不用裸 plugin API） |
| `frontend/tests/` | 卡片与默认开关 |
| `.github/workflows/release.yml` | secrets、`uploadUpdaterJson: true`、动态 body |
| `docs/zh/runbook-l3-acceptance/v1/` | 检查更新勾项 |

---

## 12. 待确认（实施前）

1. 仓库公开确认：`latest.json` 与安装包是否始终 **public** Release（私有仓需 token，updater 静态 JSON 路径更麻烦）？
2. 是否接受 **T0 先合 CI 签名产物**，产品 UI 随后？
3. v1 是否 **坚决不做** 启动自动检查（仅手动），把 T3 整段推迟？
4. macOS 是否需要同时产出 `darwin-aarch64`（现 CI）以外的 intel，还是明确只支持 Apple Silicon？

---

## 13. 变更记录

| 版本 | 日期 | 说明 |
|---|---|---|
| v1 | 2026-12-09 | 初稿：官方 updater + GitHub `latest.json` |
| v1 | 2026-12-09 | 实施：插件/CI/`UpdateCard`/opt-in 启动检查；`lib.rs` 启动逻辑拆至 `boot.rs` |
