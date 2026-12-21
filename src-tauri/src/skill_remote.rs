//! Remote skill packs: load a pack from GitHub (repo root / tree / raw link)
//! or any https `SKILL.md` URL.
//!
//! Boundary rules:
//! - https only; nothing is fetched in the background — this runs exclusively
//!   on an explicit user click;
//! - bytes are capped while reading (16KB body, 4KB × 5 refs), never after;
//! - the fetched pack is handed to `skill::install_pack_files`, so layout,
//!   injection blacklist, size caps and rollback are the same code that
//!   guards a local import (no second validator to drift).
//!
//! Supported URL forms:
//! - `https://github.com/<o>/<r>`                       → repo root, default branch
//! - `https://github.com/<o>/<r>/tree/<ref>/<path>`     → subdirectory of a branch
//! - `https://github.com/<o>/<r>/blob/<ref>/<path>/SKILL.md` → same as tree of parent
//! - `https://raw.githubusercontent.com/<o>/<r>/<ref>/<path>/SKILL.md`
//!   → converted into a tree fetch so referenced markdown still comes along
//! - `https://gitlab.com/<o>/<r>/-/blob/<ref>/<path>/SKILL.md` → its `/-/raw/` form
//! - any other https URL ending in `.md` → that single file, no references

use std::io::Read;
use std::time::Duration;

// Size caps are the skill module's own constants, re-exported under the
// short names this file uses — one source of truth, no drift between the
// remote pre-check and the validator that actually enforces them.
pub use crate::skill::SKILL_MD_MAX as MAX_MD;
const TIMEOUT_SECS: u64 = 15;
const UA: &str = "bonsai-skill-loader";

#[derive(Debug, Clone, PartialEq)]
pub enum Plan {
    /// Resolve through the GitHub git trees API (gets nested markdown).
    Github {
        owner: String,
        repo: String,
        git_ref: Option<String>,
        path: String,
    },
    /// A single markdown file at `url`.
    File(String),
}

/// Parse a user-supplied URL into a fetch plan. Every rejection is
/// `bad_skill_url` — the UI turns that into "链接形式不支持，看下面的示例".
pub fn parse(url: &str) -> Result<Plan, String> {
    let url = url.trim().trim_end_matches('/');
    let Some(rest) = url.strip_prefix("https://") else {
        return Err("bad_skill_url".into());
    };
    let (host, path) = rest.split_once('/').unwrap_or((rest, ""));
    let host = host.strip_prefix("www.").unwrap_or(host);
    let segs: Vec<&str> = path.split('/').filter(|s| !s.is_empty()).collect();
    match host {
        "github.com" => {
            if segs.len() < 2 {
                return Err("bad_skill_url".into());
            }
            let (owner, repo) = (segs[0].to_string(), segs[1].to_string());
            if segs.len() == 2 {
                return Ok(Plan::Github {
                    owner,
                    repo,
                    git_ref: None,
                    path: String::new(),
                });
            }
            match (segs.get(2), segs.len()) {
                (Some(&"tree"), 4) => Ok(Plan::Github {
                    owner,
                    repo,
                    git_ref: Some(segs[3].to_string()),
                    path: String::new(),
                }),
                (Some(&"tree"), n) if n > 4 => Ok(Plan::Github {
                    owner,
                    repo,
                    git_ref: Some(segs[3].to_string()),
                    path: segs[4..].join("/"),
                }),
                (Some(&"blob"), n) if n >= 5 && segs.last().is_some_and(|s| s.ends_with(".md")) => {
                    let file_path = segs[4..].join("/");
                    let dir = file_path
                        .strip_suffix("/SKILL.md")
                        .or_else(|| file_path.strip_suffix("SKILL.md"))
                        .unwrap_or(&file_path)
                        .trim_end_matches('/')
                        .to_string();
                    if segs.last() == Some(&"SKILL.md") {
                        Ok(Plan::Github {
                            owner,
                            repo,
                            git_ref: Some(segs[3].to_string()),
                            path: dir,
                        })
                    } else {
                        Ok(Plan::File(format!(
                            "https://raw.githubusercontent.com/{owner}/{repo}/{}/{file_path}",
                            segs[3]
                        )))
                    }
                }
                _ => Err("bad_skill_url".into()),
            }
        }
        "raw.githubusercontent.com" => {
            if segs.len() >= 4 && segs.last() == Some(&"SKILL.md") {
                Ok(Plan::Github {
                    owner: segs[0].to_string(),
                    repo: segs[1].to_string(),
                    git_ref: Some(segs[2].to_string()),
                    path: segs[3..segs.len() - 1].join("/"),
                })
            } else if url.ends_with(".md") {
                Ok(Plan::File(url.to_string()))
            } else {
                Err("bad_skill_url".into())
            }
        }
        "gitlab.com" if url.contains("/-/blob/") && url.ends_with(".md") => {
            Ok(Plan::File(url.replace("/-/blob/", "/-/raw/")))
        }
        _ if url.ends_with(".md") => Ok(Plan::File(url.to_string())),
        _ => Err("bad_skill_url".into()),
    }
}

/// Derive a pack id from the plan (`<repo>` for a repo root, the folder name
/// for a subdirectory, the folder above the file otherwise).
pub fn derive_id(plan: &Plan) -> String {
    let raw = match plan {
        Plan::Github { repo, path, .. } => {
            if path.is_empty() {
                repo.clone()
            } else {
                path.rsplit('/').next().unwrap_or(repo).to_string()
            }
        }
        Plan::File(u) => {
            // Only the path half counts — never the host.
            let no_query = u.split(['?', '#']).next().unwrap_or(u);
            let path = no_query
                .split("://")
                .nth(1)
                .and_then(|rest| rest.split_once('/'))
                .map(|(_, p)| p)
                .unwrap_or(no_query);
            let mut segs: Vec<&str> = path.split('/').filter(|s| !s.is_empty()).collect();
            if segs.last().is_some_and(|s| s.ends_with(".md")) {
                segs.pop();
            }
            segs.last().map(|s| s.to_string()).unwrap_or_default()
        }
    };
    crate::skill::sanitize_skill_id(&raw).unwrap_or_else(|| "remote-skill".into())
}

fn agent() -> ureq::Agent {
    ureq::AgentBuilder::new()
        .timeout(Duration::from_secs(TIMEOUT_SECS))
        .redirects(0)
        .user_agent(UA)
        .build()
}

/// 远程 skill URL 复用 Web SSRF 内核；仅 https，且每跳重验。
fn guard_url(raw: &str) -> Result<url::Url, String> {
    let parsed = crate::webtools::validate_url(raw).map_err(|_| "bad_skill_url".to_string())?;
    if parsed.scheme() != "https" {
        return Err("bad_skill_url".into());
    }
    Ok(parsed)
}

fn follow_skill_redirect(url: &mut url::Url, location: Option<&str>) -> Result<(), String> {
    let loc = location.ok_or_else(|| "skill_network".to_string())?;
    let next = url
        .join(loc.trim())
        .map_err(|_| "bad_skill_url".to_string())?;
    *url = guard_url(next.as_str())?;
    Ok(())
}

fn get_checked(
    agent: &ureq::Agent,
    raw: &str,
    accept: Option<&str>,
) -> Result<ureq::Response, String> {
    let mut url = guard_url(raw)?;
    for _ in 0..5 {
        let resp = match agent.get(url.as_str()).set("Accept", accept.unwrap_or("*/*")).call() {
            Ok(r) => r,
            Err(ureq::Error::Status(code, resp)) if (300..400).contains(&code) => {
                follow_skill_redirect(&mut url, resp.header("location"))?;
                continue;
            }
            Err(e) => return Err(map_err(e)),
        };
        if (300..400).contains(&resp.status()) {
            follow_skill_redirect(&mut url, resp.header("location"))?;
            continue;
        }
        return Ok(resp);
    }
    Err("skill_network".into())
}

fn map_err(e: ureq::Error) -> String {
    match e {
        ureq::Error::Status(404, _) => "skill_not_found".into(),
        ureq::Error::Status(403, _) | ureq::Error::Status(429, _) => "skill_rate_limited".into(),
        _ => "skill_network".into(),
    }
}

/// Percent-encode the few characters that can legally appear in a branch or
/// path but would break a query string. No extra dependency for this.
fn pct_segment(s: &str) -> String {
    let mut out = String::new();
    for b in s.bytes() {
        if b.is_ascii_alphanumeric() || matches!(b, b'-' | b'_' | b'.' | b'~') {
            out.push(b as char);
        } else {
            out.push_str(&format!("%{b:02X}"));
        }
    }
    out
}

fn pct(s: &str) -> String {
    let mut out = String::new();
    for b in s.bytes() {
        if b.is_ascii_alphanumeric() || matches!(b, b'-' | b'_' | b'.' | b'~' | b'/') {
            out.push(b as char);
        } else {
            out.push_str(&format!("%{b:02X}"));
        }
    }
    out
}

fn get_text(agent: &ureq::Agent, url: &str, limit: usize) -> Result<String, String> {
    let resp = get_checked(agent, url, None)?;
    let mut buf = Vec::new();
    resp.into_reader()
        .take(limit as u64 + 1)
        .read_to_end(&mut buf)
        .map_err(|_| "skill_network".to_string())?;
    if buf.len() > limit {
        return Err("skill_too_large".into());
    }
    String::from_utf8(buf).map_err(|_| "skill_invalid".to_string())
}

fn get_json(agent: &ureq::Agent, url: &str) -> Result<serde_json::Value, String> {
    let resp = get_checked(agent, url, Some("application/vnd.github+json"))?;
    resp.into_json().map_err(|_| "skill_network".to_string())
}

fn api_url(owner: &str, repo: &str, suffix: &str) -> String {
    format!("https://api.github.com/repos/{owner}/{repo}/{suffix}")
}

fn raw_url(owner: &str, repo: &str, git_ref: &str, path: &str) -> String {
    format!(
        "https://raw.githubusercontent.com/{owner}/{repo}/{}/{}",
        pct(git_ref),
        pct(path)
    )
}

fn fetch_github_pack(
    agent: &ureq::Agent,
    owner: &str,
    repo: &str,
    git_ref: &str,
    dir_path: &str,
    fallback_id: String,
) -> Result<(String, Vec<(String, String)>), String> {
    let tree = get_json(
        agent,
        &api_url(
            owner,
            repo,
            &format!("git/trees/{}?recursive=1", pct_segment(git_ref)),
        ),
    )?;
    let blobs = tree_blobs(&tree)?;
    let skill_rel = pick_skill_md(&blobs, dir_path)?;
    let pack_dir = skill_rel
        .strip_suffix("/SKILL.md")
        .or_else(|| skill_rel.strip_suffix("SKILL.md"))
        .unwrap_or("")
        .trim_end_matches('/')
        .to_string();
    let id = if pack_dir.is_empty() {
        fallback_id
    } else {
        crate::skill::sanitize_skill_id(pack_dir.rsplit('/').next().unwrap_or(&pack_dir))
            .unwrap_or(fallback_id)
    };
    let skill_meta = blobs
        .iter()
        .find(|(p, _)| p == &skill_rel)
        .ok_or("skill_not_found")?;
    if skill_meta.1 > MAX_MD {
        return Err("skill_too_large".into());
    }
    let skill_body = get_text(agent, &raw_url(owner, repo, git_ref, &skill_rel), MAX_MD)?;
    let mut files = vec![("SKILL.md".to_string(), skill_body.clone())];
    let mentions = crate::skill::mentioned_pack_paths(&skill_body).unwrap_or_default();
    let cap = crate::skill::PACK_COPY_MAX_FILES.saturating_sub(1);
    for rel in mentions.into_iter().take(cap) {
        let remote = if pack_dir.is_empty() {
            rel.clone()
        } else {
            format!("{pack_dir}/{rel}")
        };
        let Some((_, size)) = blobs.iter().find(|(p, _)| p == &remote) else {
            continue;
        };
        if *size > crate::skill::PACK_COPY_FILE_MAX {
            continue;
        }
        if let Ok(text) = get_text(
            agent,
            &raw_url(owner, repo, git_ref, &remote),
            crate::skill::PACK_COPY_FILE_MAX,
        ) {
            files.push((rel, text));
        }
    }
    Ok((id, files))
}

fn tree_blobs(tree: &serde_json::Value) -> Result<Vec<(String, usize)>, String> {
    let arr = tree
        .get("tree")
        .and_then(|v| v.as_array())
        .ok_or("skill_not_found")?;
    Ok(arr
        .iter()
        .filter(|e| e.get("type").and_then(|t| t.as_str()) == Some("blob"))
        .filter_map(|e| {
            let path = e.get("path")?.as_str()?.to_string();
            let size = e.get("size").and_then(|s| s.as_u64()).unwrap_or(0) as usize;
            Some((path, size))
        })
        .collect())
}

fn pick_skill_md(blobs: &[(String, usize)], dir_path: &str) -> Result<String, String> {
    let direct = if dir_path.is_empty() {
        "SKILL.md".to_string()
    } else {
        format!("{dir_path}/SKILL.md")
    };
    if blobs.iter().any(|(p, _)| p == &direct) {
        return Ok(direct);
    }
    let prefix = if dir_path.is_empty() {
        String::new()
    } else {
        format!("{dir_path}/")
    };
    let mut found: Vec<String> = blobs
        .iter()
        .map(|(p, _)| p.clone())
        .filter(|p| p.ends_with("/SKILL.md") || p == "SKILL.md")
        .filter(|p| prefix.is_empty() || p.starts_with(&prefix))
        .collect();
    found.sort();
    found.dedup();
    match found.len() {
        0 => Err("skill_not_found".into()),
        1 => Ok(found.remove(0)),
        _ => {
            let ids: Vec<String> = found
                .iter()
                .filter_map(|p| {
                    p.strip_suffix("/SKILL.md")
                        .or_else(|| p.strip_suffix("SKILL.md"))
                        .map(|d| d.trim_end_matches('/'))
                        .and_then(|d| d.rsplit('/').next())
                        .and_then(crate::skill::sanitize_skill_id)
                })
                .take(12)
                .collect();
            Err(format!("skill_multi:{}", ids.join(",")))
        }
    }
}

/// Fetch a pack. Returns the derived id plus `(relative path, content)` pairs
/// ready for `skill::install_pack_files`.
pub fn fetch(url: &str) -> Result<(String, Vec<(String, String)>), String> {
    let plan = parse(url)?;
    let id = derive_id(&plan);
    let agent = agent();
    match plan {
        Plan::Github {
            owner,
            repo,
            git_ref,
            path,
        } => {
            let git_ref = match git_ref {
                Some(r) => r,
                None => {
                    let v = get_json(&agent, &api_url(&owner, &repo, ""))?;
                    v.get("default_branch")
                        .and_then(|b| b.as_str())
                        .unwrap_or("main")
                        .to_string()
                }
            };
            let dir_path = path.strip_suffix("/SKILL.md").unwrap_or(&path).to_string();
            fetch_github_pack(&agent, &owner, &repo, &git_ref, &dir_path, id)
        }
        Plan::File(u) => Ok((
            id,
            vec![("SKILL.md".to_string(), get_text(&agent, &u, MAX_MD)?)],
        )),
    }
}

// ---------------------------------------------------------------- tests

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn fetch_rejects_loopback_skill_url() {
        let err = fetch("https://127.0.0.1/pack/SKILL.md").unwrap_err();
        assert_eq!(err, "bad_skill_url");
    }

    #[test]
    fn parses_github_forms() {
        assert_eq!(
            parse("https://github.com/acme/skills").unwrap(),
            Plan::Github {
                owner: "acme".into(),
                repo: "skills".into(),
                git_ref: None,
                path: String::new(),
            }
        );
        assert_eq!(
            parse("https://github.com/acme/skills/tree/main/gmp").unwrap(),
            Plan::Github {
                owner: "acme".into(),
                repo: "skills".into(),
                git_ref: Some("main".into()),
                path: "gmp".into(),
            }
        );
        // raw link to SKILL.md is upgraded to a tree fetch so refs travel.
        assert_eq!(
            parse("https://raw.githubusercontent.com/acme/skills/main/gmp/SKILL.md").unwrap(),
            Plan::Github {
                owner: "acme".into(),
                repo: "skills".into(),
                git_ref: Some("main".into()),
                path: "gmp".into(),
            }
        );
        assert_eq!(
            parse("https://github.com/acme/skills/blob/main/gmp/SKILL.md").unwrap(),
            Plan::Github {
                owner: "acme".into(),
                repo: "skills".into(),
                git_ref: Some("main".into()),
                path: "gmp".into(),
            }
        );
        assert_eq!(
            parse("https://www.github.com/acme/skills/tree/main/gmp").unwrap(),
            Plan::Github {
                owner: "acme".into(),
                repo: "skills".into(),
                git_ref: Some("main".into()),
                path: "gmp".into(),
            }
        );
    }

    #[test]
    fn parses_file_forms() {
        assert_eq!(
            parse("https://gitlab.com/acme/skills/-/blob/main/gmp/SKILL.md").unwrap(),
            Plan::File("https://gitlab.com/acme/skills/-/raw/main/gmp/SKILL.md".into())
        );
        assert_eq!(
            parse("https://example.com/packs/gmp/SKILL.md").unwrap(),
            Plan::File("https://example.com/packs/gmp/SKILL.md".into())
        );
        assert_eq!(
            parse("https://example.com/x.md").unwrap(),
            Plan::File("https://example.com/x.md".into())
        );
    }

    #[test]
    fn rejects_non_https_and_unknown_shapes() {
        for bad in [
            "http://github.com/acme/skills",
            "github.com/acme/skills",
            "https://github.com/acme",
            "https://example.com/packs/gmp.zip",
            "",
        ] {
            assert!(
                matches!(parse(bad), Err(ref e) if e == "bad_skill_url"),
                "{bad}"
            );
        }
    }

    #[test]
    fn derives_ids_from_each_shape() {
        let root = "https://github.com/acme/skills";
        assert_eq!(derive_id(&parse(root).unwrap()), "skills");
        let tree = "https://github.com/acme/skills/tree/main/GMP-Assistant";
        assert_eq!(derive_id(&parse(tree).unwrap()), "gmp-assistant");
        let raw = "https://raw.githubusercontent.com/acme/skills/main/gmp/SKILL.md";
        assert_eq!(derive_id(&parse(raw).unwrap()), "gmp");
        let gitlab = "https://gitlab.com/acme/skills/-/blob/main/My%20Pack/SKILL.md";
        assert_eq!(derive_id(&parse(gitlab).unwrap()), "my-20pack");
        // No usable segment → stable fallback, never an empty id.
        assert_eq!(
            derive_id(&Plan::File("https://example.com/SKILL.md".into())),
            "remote-skill"
        );
    }

    #[test]
    fn sanitize_keeps_charset_valid() {
        assert_eq!(
            crate::skill::sanitize_skill_id("GMP__助手  v2").unwrap(),
            "gmp-v2"
        );
        assert_eq!(crate::skill::sanitize_skill_id("--x--").unwrap(), "x");
        assert!(crate::skill::sanitize_skill_id("***").is_none());
        assert!(crate::skill::sanitize_skill_id("ab").unwrap().len() <= 40);
    }

    #[test]
    fn pct_keeps_slashes_and_encodes_spaces() {
        assert_eq!(pct("skills/gmp v2"), "skills/gmp%20v2");
        assert_eq!(pct("a/b-c_d.e~f"), "a/b-c_d.e~f");
        assert_eq!(pct_segment("feature/foo"), "feature%2Ffoo");
    }

    #[test]
    fn pick_skill_discovers_nested_or_lists_many() {
        let one = vec![
            ("skills/gmp/SKILL.md".into(), 10usize),
            ("README.md".into(), 4),
        ];
        assert_eq!(pick_skill_md(&one, "").unwrap(), "skills/gmp/SKILL.md");
        let many = vec![
            ("skills/a/SKILL.md".into(), 10usize),
            ("skills/b/SKILL.md".into(), 10usize),
        ];
        let err = pick_skill_md(&many, "").unwrap_err();
        assert!(err.starts_with("skill_multi:"), "{err}");
        assert!(err.contains('a') && err.contains('b'), "{err}");
    }
}
