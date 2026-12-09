# Updater 签名密钥（运维）

私钥**不进仓库**。本机生成文件默认在 `.secrets/tauri-updater.key`（已 gitignore）。

## 生成（推荐无密码，CI 更稳）

```bash
mkdir -p .secrets
rm -f .secrets/tauri-updater.key .secrets/tauri-updater.key.pub
pnpm tauri signer generate -w .secrets/tauri-updater.key --ci --password ''
```

把终端打印的 / `.key.pub` 内容写入 `src-tauri/tauri.conf.json` → `plugins.updater.pubkey`（与 `.key.pub` 单行一致）。

> 即使 `--password ''`，密钥文件解码后仍可能显示 `rsign encrypted secret key`；此时 CI 的
> `TAURI_SIGNING_PRIVATE_KEY_PASSWORD` **必须为空**（不要填占位符、不要填错旧密码）。

## 配置 GitHub Actions

仓库 Settings → Secrets and variables → Actions：

| Secret | 内容 |
|---|---|
| `TAURI_SIGNING_PRIVATE_KEY` | **私钥文件全文**（`.secrets/tauri-updater.key` 整文件，通常一行 base64） |
| `TAURI_SIGNING_PRIVATE_KEY_PASSWORD` | 生成时的密码；**无密码则删除该 secret 或设为空** |

本机写入 secret（需 `gh auth login` 且有 admin）：

```bash
gh secret set TAURI_SIGNING_PRIVATE_KEY < .secrets/tauri-updater.key
# 无密码时删掉错误密码，避免 Missing comment in secret key：
gh secret delete TAURI_SIGNING_PRIVATE_KEY_PASSWORD || true
```

本地校验公钥：

```bash
cat .secrets/tauri-updater.key.pub
# 应与 tauri.conf.json plugins.updater.pubkey 完全一致
```

## 故障

### `Missing comment in secret key`

```text
failed to decode secret key: incorrect updater private key password: Missing comment in secret key
```

含义：私钥解密失败或内容不是完整 Tauri 私钥（错密码、贴了公钥、截断）。

1. 确认 secret 是 **`.key` 私文**，不是 `.key.pub` / 不是 `pubkey` 配置值。
2. 密码与生成时一致；无密码 → **删除** `TAURI_SIGNING_PRIVATE_KEY_PASSWORD`。
3. 仍失败则按上文重新 `signer generate`，更新 `pubkey` + 两个 secret，再推 tag。

### `Invalid symbol 10, offset …`

```text
failed to decode base64 secret key: … Invalid symbol 10, offset 348
```

含义：ASCII **10 = 换行**。`.key` 是单行 base64，文件或 env 末尾多了 `\n`，解码器把换行当成 base64 字符。Release workflow 会在写入前 strip 空白；若仍复现，检查 secret 是否被粘贴成多行且中间插入了非法字符。

丢失私钥或密码后无法向已装用户继续推送签名更新，须离线备份；轮换密钥需发带新公钥的安装包。
