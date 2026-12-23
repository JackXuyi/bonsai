//! Built-in file tools (P3-2 + v2/v3 + plan-task-delivery M0).
//!
//! One provider scoped to the app workspace (default) plus directories the user
//! explicitly added (`tools.fs.roots`). Empty user roots still mounts the app
//! sandbox. The safety story rests on ONE kernel — [`resolve_in_roots`] —
//! that every tool call must pass before any I/O:
//!
//! 1. absolute paths only (the model must list/search first, never guess);
//! 2. canonicalize (expands symlinks — an in-root link pointing at
//!    `/etc/passwd` resolves OUTSIDE and is rejected by the prefix check);
//! 3. component-wise prefix match, not `starts_with` on strings (root
//!    `/a/b` must not accept `/a/b-evil`);
//! 4. write-target filenames reject separators, `.`/`..` and control chars
//!    (deviation from plan §3.2's allowlist: the original `[A-Za-z0-9._\- ]`
//!    would ban CJK filenames; the denylist below blocks the actual escape
//!    vectors, and the prefix check above is the real boundary).
//!
//! Copy / move / delete are Ask-tier, same-root-set, **files only** (no
//! recursive dir ops, no overwrite on copy/move) — plan-files/v2 + v3.
//!
//! PDF text-layer read (docs/zh/plan-pdf-read/v1): `.pdf` is a narrow
//! exception to the binary denylist — `fs_read` extracts text via
//! `pdf-extract` (no OCR). Other binaries stay rejected.
//!
//! File split (plan-line-budget-split A2, AGENTS §12): behavior unchanged;
//! `crate::filetools::*` re-exports keep stable paths.

mod app_workspace;
mod caps;
mod edit;
mod error;
mod mutate;
mod path;
/// Public so `generate_handler!` can see command inventory macros.
pub mod provider;
mod read;

#[cfg(test)]
mod tests;

pub use error::FileError;
pub use path::resolve_in_roots;
pub use provider::{
    builtin_descriptors, fs_pick_directory, fs_root_add, fs_root_remove, fs_set_config, fs_status,
    write_skips_ask, FileToolsProvider, FsStatus,
};

pub(crate) use app_workspace::{
    effective_workspace, ensure_app_dirs, memory_dir,
    project_workspace_rel_path,
};
#[cfg(test)]
pub(crate) use app_workspace::ensure_session_dirs;
pub use app_workspace::workspace_dir;
pub(crate) use caps::{cloud_read_enabled, fs_enabled, load_roots};
pub(crate) use caps::{SENSITIVE_EXTENSIONS, TEXT_EXTENSIONS};

#[cfg(test)]
pub(crate) use caps::{
    MAX_PDF_FILE_BYTES, MAX_PDF_PAGES, READ_SUMMARY_CHARS, SETTING_ENABLED, UNTRUSTED_TAG,
};
#[cfg(test)]
pub(crate) use mutate::TEMP_PREFIX;
#[cfg(test)]
pub(crate) use provider::{fs_root_add_inner, fs_root_remove_inner, set_flag};
