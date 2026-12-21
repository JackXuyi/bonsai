//! Path resolve / canonicalize kernel.
use std::path::{Component, Path, PathBuf};

use super::error::FileError;

// ---------------------------------------------------------------- path kernel

/// Canonicalize the longest *existing* prefix of `path` and re-attach the
/// missing tail. Used for write targets whose final component does not
/// exist yet (their parent must exist — we never create nested dirs).
fn canonicalize_longest(path: &Path) -> Result<PathBuf, FileError> {
    if let Ok(c) = path.canonicalize() {
        return Ok(c);
    }
    let file_name = path.file_name().ok_or_else(FileError::relative)?;
    let parent = path.parent().ok_or_else(FileError::relative)?;
    let canon_parent = parent.canonicalize().map_err(|_| FileError::not_found())?;
    Ok(canon_parent.join(file_name))
}

/// Component-wise containment: does `target` live inside `root` (or equal
/// it)? Component comparison, never string prefixes — `/a/b-evil` is NOT
/// inside root `/a/b`.
pub(crate) fn within_root(target: &Path, root: &Path) -> bool {
    let t: Vec<Component> = target.components().collect();
    let r: Vec<Component> = root.components().collect();
    t.len() >= r.len() && t[..r.len()] == r[..]
}

/// Filename denylist (any path component): no separators (impossible inside
/// a component), no `.`/`..`, no control characters. Everything else (CJK,
/// spaces, dashes) passes; the real boundary is the prefix check.
fn filename_ok(name: &str) -> bool {
    !name.is_empty()
        && name != "."
        && name != ".."
        && !name.contains(['/', '\\', '\0'])
        && !name.chars().any(char::is_control)
}

/// 授权根本身也要过门：IPC 可传入任意绝对路径，不能把 `/`、家目录或系统树收成 root。
pub(crate) fn assert_root_allowed(canon: &Path) -> Result<(), String> {
    if root_forbidden(canon) {
        return Err("fs_root_forbidden:不能授权系统目录、家目录或整个磁盘".into());
    }
    Ok(())
}

fn root_forbidden(canon: &Path) -> bool {
    if canon == Path::new("/") {
        return true;
    }
    const EXACT: &[&str] = &[
        "/System",
        "/usr",
        "/bin",
        "/sbin",
        "/etc",
        "/private",
        "/private/etc",
        "/private/var",
        "/var",
        "/Library",
        "/dev",
        "/opt",
        "/Applications",
        "/Volumes",
        "/Users",
        "/tmp",
        "/private/tmp",
        "/cores",
        "/home",
    ];
    if EXACT.iter().any(|p| canon == Path::new(p)) {
        return true;
    }
    const TREES: &[&str] = &[
        "/System",
        "/usr",
        "/bin",
        "/sbin",
        "/etc",
        "/private/etc",
        "/dev",
        "/Library",
    ];
    if TREES.iter().any(|p| canon.starts_with(p)) {
        return true;
    }
    if let Ok(home) = std::env::var("HOME") {
        if let Ok(home) = PathBuf::from(home).canonicalize() {
            if canon == home || home.starts_with(canon) {
                return true;
            }
        }
    }
    false
}

/// The one gate every file tool call passes. Returns the matched root index
/// and the fully resolved (canonical) path. Non-existent targets are
/// allowed through — callers decide whether that is an error for their
/// operation (`fs_read` → not_found; `fs_write` → fine).
pub fn resolve_in_roots(roots: &[PathBuf], raw: &str) -> Result<(usize, PathBuf), FileError> {
    if raw.is_empty() || raw.contains('\0') {
        return Err(FileError::bad_filename(raw));
    }
    let p = Path::new(raw);
    if !p.is_absolute() {
        return Err(FileError::relative());
    }
    // Denylist over EVERY component (not just the final name): `../x.md`
    // must die here, before any canonicalize gives it a legal-looking home.
    for comp in p.components() {
        match comp {
            Component::Normal(name) => {
                let name = name.to_string_lossy();
                if !filename_ok(&name) {
                    return Err(FileError::bad_filename(&name));
                }
            }
            Component::CurDir | Component::ParentDir => {
                return Err(FileError::bad_filename(&comp.as_os_str().to_string_lossy()))
            }
            Component::RootDir | Component::Prefix(_) => {}
        }
    }
    // Roots are validated first: a deleted root must surface as
    // fs_root_missing, never leak into the target's error.
    let canon_roots = roots
        .iter()
        .map(|root| {
            if !root.exists() {
                return Err(FileError::root_missing());
            }
            root.canonicalize().map_err(|_| FileError::root_missing())
        })
        .collect::<Result<Vec<PathBuf>, FileError>>()?;
    let canon = canonicalize_longest(p)?;
    for (idx, canon_root) in canon_roots.iter().enumerate() {
        if within_root(&canon, canon_root) {
            return Ok((idx, canon));
        }
    }
    Err(FileError::outside())
}
