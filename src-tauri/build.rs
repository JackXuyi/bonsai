fn main() {
    // The Ollama sidecar is declared via `bundle.externalBin` in
    // tauri.conf.json, and tauri-build hard-fails when the file is missing.
    // `pnpm llm:sidecar` fetches the real binary; until then, a placeholder
    // executable keeps `cargo check` / `tauri dev` working. The placeholder
    // exits immediately when spawned — the app logs one warning and the
    // model legs degrade to their rule-based fallbacks, exactly like a
    // missing binary.
    //
    // Release / `tauri build` MUST ship the real CLI + llama-server runtime
    // (bundle.externalBin + bundle.resources). Refuse to compile a package
    // that would otherwise embed the placeholder.
    ensure_sidecar_placeholder();
    require_real_sidecar_for_release();
    stage_sidecar_runtime();
    tauri_build::build()
}

fn is_release_profile() -> bool {
    std::env::var("PROFILE").ok().as_deref() == Some("release")
}

fn sidecar_path() -> Option<std::path::PathBuf> {
    let arch = match std::env::consts::ARCH {
        "aarch64" => "aarch64",
        "x86_64" => "x86_64",
        _ => return None,
    };
    let triple = match std::env::consts::OS {
        "macos" => "apple-darwin",
        "windows" => "pc-windows-msvc",
        "linux" => "unknown-linux-gnu",
        _ => return None,
    };
    let windows = triple == "pc-windows-msvc";
    let file = format!(
        "ollama-{arch}-{triple}{}",
        if windows { ".exe" } else { "" }
    );
    Some(std::path::Path::new("binaries").join(file))
}

fn runner_name() -> &'static str {
    if cfg!(windows) {
        "llama-server.exe"
    } else {
        "llama-server"
    }
}

fn is_placeholder(path: &std::path::Path) -> bool {
    let Ok(meta) = std::fs::metadata(path) else {
        return true;
    };
    // Real Ollama CLI is tens of MB; the build.rs stub is <1KB.
    if meta.len() >= 1_048_576 {
        return false;
    }
    let Ok(bytes) = std::fs::read(path) else {
        return true;
    };
    let end = bytes.len().min(256);
    String::from_utf8_lossy(&bytes[..end]).contains("bonsai placeholder")
}

/// Packaging path: refuse release builds that would ship a stub or omit the
/// v0.40+ inference runner that `bundle.resources` is supposed to carry.
fn require_real_sidecar_for_release() {
    if !is_release_profile() {
        return;
    }
    let Some(path) = sidecar_path() else {
        return; // unsupported host — leave the miss to tauri-build
    };
    if !path.exists() || is_placeholder(&path) {
        panic!(
            "release build needs the real Ollama sidecar at {} — run `pnpm llm:sidecar` before `pnpm app:build`",
            path.display()
        );
    }
    let runner = std::path::Path::new("binaries")
        .join("ollama-runtime")
        .join(runner_name());
    if !runner.exists() {
        panic!(
            "release build needs {} (Ollama v0.40+ runtime) — run `pnpm llm:sidecar` before `pnpm app:build`",
            runner.display()
        );
    }
}

/// Since v0.40 Ollama's inference engine is a separate `llama-server`
/// executable (+ dylibs) that `ollama` looks for next to its own binary.
/// tauri-build only copies the externalBin itself into `target/<profile>/`,
/// so mirror the staged runtime from `binaries/ollama-runtime/` alongside it.
/// Packaged apps also ship the same tree via `bundle.resources` and stage it
/// next to the CLI at first launch (`llm::serve::stage_packaged_runtime`).
fn stage_sidecar_runtime() {
    let src = std::path::Path::new("binaries").join("ollama-runtime");
    if !src.is_dir() {
        return; // `pnpm llm:sidecar` has not staged the runtime yet
    }
    println!("cargo:rerun-if-changed=binaries/ollama-runtime");

    // OUT_DIR nests as target/<profile>/build/<pkg>/<hash>/out, so walk up to
    // the ancestor whose name is the profile ("debug" / "release").
    let Ok(out_dir) = std::env::var("OUT_DIR") else {
        return;
    };
    let profile = std::env::var("PROFILE").unwrap_or_default();
    if profile.is_empty() {
        return;
    }
    let Some(dest) = std::path::Path::new(&out_dir)
        .ancestors()
        .find(|p| p.file_name().and_then(|n| n.to_str()) == Some(profile.as_str()))
    else {
        return;
    };

    let Ok(entries) = std::fs::read_dir(&src) else {
        return;
    };
    for entry in entries.flatten() {
        let from = entry.path();
        let to = dest.join(entry.file_name());
        let Ok(file_type) = entry.file_type() else {
            continue;
        };
        if file_type.is_symlink() {
            // Versioned dylib names are real files; the unversioned ones are
            // symlinks that the runtime's install names rely on. Windows
            // runners often cannot create symlinks without developer mode,
            // so materialise a real copy there instead.
            if let Ok(target) = std::fs::read_link(&from) {
                let _ = std::fs::remove_file(&to);
                #[cfg(unix)]
                let _ = std::os::unix::fs::symlink(&target, &to);
                #[cfg(windows)]
                {
                    let parent = from.parent().unwrap_or(std::path::Path::new("."));
                    let resolved = parent.join(target);
                    let _ = std::fs::copy(&resolved, &to);
                }
            }
        } else if file_type.is_dir() {
            // MLX runtime lives in mlx_metal_v3/ / mlx_metal_v4/ subdirs.
            copy_dir_contents(&from, &to);
        } else if std::fs::copy(&from, &to).is_ok() {
            #[cfg(unix)]
            {
                use std::os::unix::fs::PermissionsExt;
                let _ = std::fs::set_permissions(&to, std::fs::Permissions::from_mode(0o755));
            }
        }
    }
}

fn copy_dir_contents(from: &std::path::Path, to: &std::path::Path) {
    if std::fs::create_dir_all(to).is_err() {
        return;
    }
    let Ok(entries) = std::fs::read_dir(from) else {
        return;
    };
    for entry in entries.flatten() {
        let src_path = entry.path();
        let dst_path = to.join(entry.file_name());
        let Ok(file_type) = entry.file_type() else {
            continue;
        };
        if file_type.is_dir() {
            copy_dir_contents(&src_path, &dst_path);
        } else if std::fs::copy(&src_path, &dst_path).is_ok() {
            #[cfg(unix)]
            {
                use std::os::unix::fs::PermissionsExt;
                let _ = std::fs::set_permissions(&dst_path, std::fs::Permissions::from_mode(0o755));
            }
        }
    }
}

fn ensure_sidecar_placeholder() {
    let Some(path) = sidecar_path() else {
        return; // unsupported platform: leave validation to tauri-build
    };
    // Never invent a stub for release — require_real_sidecar_for_release
    // will panic with the install hint instead.
    if is_release_profile() {
        return;
    }
    // `bundle.resources` maps `binaries/ollama-runtime/`; tauri-build validates
    // that the directory exists even in dev (`cargo check`). A fresh clone has
    // no fetched runtime yet, so keep an empty placeholder dir until
    // `pnpm llm:sidecar` stages the real one.
    let _ = std::fs::create_dir_all(std::path::Path::new("binaries").join("ollama-runtime"));
    if path.exists() {
        return; // real sidecar (or a previous placeholder) is in place
    }
    if std::fs::create_dir_all("binaries").is_err() {
        return;
    }
    // A tiny text file is enough for tauri-build's existence check; it exits
    // non-zero at runtime so the app logs a warning and uses rule fallbacks.
    let script = if cfg!(windows) {
        "@echo off\r\nREM bonsai placeholder: run 'pnpm llm:sidecar' for the real Ollama binary\r\nexit /b 1\r\n"
    } else {
        "#!/bin/sh\n# bonsai placeholder: run 'pnpm llm:sidecar' for the real Ollama binary\nexit 1\n"
    };
    if std::fs::write(&path, script).is_ok() {
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            let _ = std::fs::set_permissions(&path, std::fs::Permissions::from_mode(0o755));
        }
        println!(
            "cargo:warning=llm sidecar placeholder created at {} — run 'pnpm llm:sidecar' for the real binary",
            path.display()
        );
    }
}
