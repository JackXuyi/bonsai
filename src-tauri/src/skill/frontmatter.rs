//! SKILL.md frontmatter：兼容 Agent Skills 常见写法（引号、`|` / `>` 多行）。
//! 只取 name / description / 可选 version；其余键忽略。不做完整 YAML 解析。

use super::SkillError;

pub(crate) fn normalize_newlines(text: &str) -> String {
    let text = text.strip_prefix('\u{feff}').unwrap_or(text);
    text.replace("\r\n", "\n").replace('\r', "\n")
}

pub(crate) fn parse_frontmatter(
    text: &str,
) -> Result<(String, String, Option<String>, String), SkillError> {
    let text = normalize_newlines(text);
    let rest = text
        .strip_prefix("---\n")
        .ok_or(SkillError::Invalid("missing frontmatter"))?;
    let end = rest
        .find("\n---")
        .ok_or(SkillError::Invalid("unterminated frontmatter"))?;
    let fm = &rest[..end];
    let body = rest[end + 4..]
        .strip_prefix('\n')
        .unwrap_or(&rest[end + 4..])
        .to_string();
    let (name, description, version) = parse_fields(fm)?;
    let name = name
        .filter(|s| !s.is_empty())
        .ok_or(SkillError::Invalid("missing name"))?;
    let description = description
        .filter(|s| !s.is_empty())
        .ok_or(SkillError::Invalid("missing description"))?;
    let version = version.filter(|s| !s.is_empty());
    Ok((name, description, version, body))
}

fn parse_fields(fm: &str) -> Result<(Option<String>, Option<String>, Option<String>), SkillError> {
    let lines: Vec<&str> = fm.lines().collect();
    let mut i = 0;
    let mut name = None;
    let mut description = None;
    let mut version = None;
    while i < lines.len() {
        let line = lines[i];
        if let Some(v) = take_value(&lines, &mut i, line, "name") {
            name = Some(v);
            continue;
        }
        if let Some(v) = take_value(&lines, &mut i, line, "description") {
            description = Some(v);
            continue;
        }
        if let Some(v) = take_value(&lines, &mut i, line, "version") {
            version = Some(v);
            continue;
        }
        skip_unknown(&lines, &mut i, line);
    }
    Ok((name, description, version))
}

fn take_value(lines: &[&str], i: &mut usize, line: &str, key: &str) -> Option<String> {
    let prefix = format!("{key}:");
    let rest = line.strip_prefix(&prefix)?;
    *i += 1;
    Some(read_scalar(lines, i, rest))
}

fn skip_unknown(lines: &[&str], i: &mut usize, line: &str) {
    *i += 1;
    let Some((_, rest)) = line.split_once(':') else {
        return;
    };
    let rest = rest.trim();
    if rest.is_empty() || is_block_mark(rest) {
        while *i < lines.len() && is_indented_or_empty(lines[*i]) {
            *i += 1;
        }
    }
}

fn read_scalar(lines: &[&str], i: &mut usize, rest: &str) -> String {
    let rest = rest.trim();
    if rest.is_empty() || is_block_mark(rest) {
        let folded = rest.starts_with('>');
        let mut parts: Vec<String> = Vec::new();
        while *i < lines.len() && is_indented_or_empty(lines[*i]) {
            let raw = lines[*i];
            *i += 1;
            if raw.trim().is_empty() {
                if !folded {
                    parts.push(String::new());
                }
                continue;
            }
            parts.push(raw.trim().to_string());
        }
        let joined = if folded {
            parts
                .into_iter()
                .filter(|s| !s.is_empty())
                .collect::<Vec<_>>()
                .join(" ")
        } else {
            parts.join("\n")
        };
        return unquote(&joined);
    }
    unquote(rest)
}

fn is_block_mark(s: &str) -> bool {
    matches!(s, "|" | ">" | "|-" | ">-" | "|+" | ">+")
}

fn is_indented_or_empty(line: &str) -> bool {
    line.is_empty() || line.starts_with(' ') || line.starts_with('\t')
}

fn unquote(s: &str) -> String {
    let s = s.trim();
    let bytes = s.as_bytes();
    if bytes.len() >= 2
        && ((bytes[0] == b'"' && bytes[bytes.len() - 1] == b'"')
            || (bytes[0] == b'\'' && bytes[bytes.len() - 1] == b'\''))
    {
        return s[1..s.len() - 1].to_string();
    }
    s.to_string()
}
