//! 配置插值（plan-mcp-parity M4）：`${env:NAME}` / `${NAME}` / `${userHome}` / `~/`。
//! 从 `mcp_discover::expand_str` 抽出，供发现与连接路径共用。

use std::path::{Path, PathBuf};

/// VS Code / Cursor 风格插值。缺失 env 保留字面量（可见，不静默掏空）。
pub fn expand_str(s: &str, home: &str) -> String {
    let mut out = String::with_capacity(s.len());
    let bytes = s.as_bytes();
    let mut i = 0;
    while i < bytes.len() {
        if bytes[i] == b'$' && i + 1 < bytes.len() && bytes[i + 1] == b'{' {
            if let Some(end_rel) = s[i + 2..].find('}') {
                let inner = &s[i + 2..i + 2 + end_rel];
                let replacement = if inner == "userHome" || inner == "env:HOME" {
                    home.to_string()
                } else {
                    let var = inner.strip_prefix("env:").unwrap_or(inner);
                    std::env::var(var)
                        .unwrap_or_else(|_| s[i..i + end_rel + 3].to_string())
                };
                out.push_str(&replacement);
                i += end_rel + 3;
                continue;
            }
        }
        out.push(s[i..].chars().next().unwrap());
        i += s[i..].chars().next().unwrap().len_utf8();
    }
    if let Some(rest) = out.strip_prefix("~/") {
        return format!("{home}/{rest}");
    }
    out
}

pub fn expand_kv(pairs: &[(String, String)], home: &str) -> Vec<(String, String)> {
    pairs
        .iter()
        .map(|(k, v)| (k.clone(), expand_str(v, home)))
        .collect()
}

/// 解析 dotenv 风格 `KEY=VAL`（# 注释、空行忽略）；不覆盖已有 map 键。
pub fn merge_env_file(path: &Path, into: &mut Vec<(String, String)>) -> Result<(), String> {
    let text = std::fs::read_to_string(path).map_err(|e| format!("env_file: {e}"))?;
    let mut map: std::collections::HashMap<String, String> =
        into.iter().cloned().collect();
    for line in text.lines() {
        let line = line.trim();
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        let Some((k, v)) = line.split_once('=') else {
            continue;
        };
        let key = k.trim();
        if key.is_empty() || map.contains_key(key) {
            continue;
        }
        let mut val = v.trim().to_string();
        if (val.starts_with('"') && val.ends_with('"'))
            || (val.starts_with('\'') && val.ends_with('\''))
        {
            val = val[1..val.len() - 1].to_string();
        }
        map.insert(key.to_string(), val);
    }
    *into = map.into_iter().collect();
    Ok(())
}

pub fn home_dir() -> String {
    std::env::var("HOME")
        .or_else(|_| std::env::var("USERPROFILE"))
        .unwrap_or_else(|_| String::from("/"))
}

/// 解析配置中的 envFile 路径（相对用户主目录或绝对）。
pub fn resolve_env_file(raw: &str, home: &str) -> PathBuf {
    let expanded = expand_str(raw.trim(), home);
    let p = PathBuf::from(&expanded);
    if p.is_absolute() {
        p
    } else {
        PathBuf::from(home).join(p)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Write;

    #[test]
    fn expands_user_home_and_env() {
        std::env::set_var("BONSAI_EXPAND_TEST", "xyz");
        let home = "/Users/me";
        assert_eq!(expand_str("${userHome}/docs", home), "/Users/me/docs");
        assert_eq!(expand_str("${env:BONSAI_EXPAND_TEST}", home), "xyz");
        assert_eq!(expand_str("~/a", home), "/Users/me/a");
        assert!(expand_str("${env:BONSAI_EXPAND_MISSING_ZZ}", home).contains("BONSAI_EXPAND_MISSING"));
    }

    #[test]
    fn env_file_fills_missing_only() {
        let dir = std::env::temp_dir().join(format!("bonsai_env_{}", std::process::id()));
        let _ = std::fs::create_dir_all(&dir);
        let path = dir.join(".env");
        {
            let mut f = std::fs::File::create(&path).unwrap();
            writeln!(f, "# c").unwrap();
            writeln!(f, "A=1").unwrap();
            writeln!(f, "B=\"two\"").unwrap();
        }
        let mut env = vec![("A".into(), "keep".into())];
        merge_env_file(&path, &mut env).unwrap();
        let map: std::collections::HashMap<_, _> = env.into_iter().collect();
        assert_eq!(map.get("A").map(String::as_str), Some("keep"));
        assert_eq!(map.get("B").map(String::as_str), Some("two"));
        let _ = std::fs::remove_dir_all(&dir);
    }
}
