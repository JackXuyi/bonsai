# Updater 签名密钥（运维）

私钥**不进仓库**。本机生成文件默认在 `.secrets/tauri-updater.key`（已 gitignore）。

## 配置 GitHub Actions

仓库 Settings → Secrets → Actions，新增：

| Secret | 内容 |
|---|---|
| `TAURI_SIGNING_PRIVATE_KEY` | 私钥文件全文，或可读路径在 runner 上不可用时粘贴全文 |
| `TAURI_SIGNING_PRIVATE_KEY_PASSWORD` | 若生成时设了密码则填；无密码可空字符串或不设 |

本地校验：

```bash
# 查看公钥（应与 src-tauri/tauri.conf.json plugins.updater.pubkey 一致）
cat .secrets/tauri-updater.key.pub

# 写入 secret（需 gh 登录且有 admin）
gh secret set TAURI_SIGNING_PRIVATE_KEY < .secrets/tauri-updater.key
```

丢失私钥后无法向已装用户继续推送签名更新，须离线备份。
