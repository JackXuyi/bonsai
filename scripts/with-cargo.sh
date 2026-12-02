#!/usr/bin/env bash
# Ensure rustup's cargo is on PATH. GUI / IDE terminals often inherit a PATH
# without ~/.cargo/bin, which makes `tauri` fail with:
#   failed to run 'cargo metadata' ... No such file or directory (os error 2)
set -euo pipefail

if [[ -f "${HOME}/.cargo/env" ]]; then
  # shellcheck source=/dev/null
  source "${HOME}/.cargo/env"
fi

if ! command -v cargo >/dev/null 2>&1; then
  echo "error: cargo not found on PATH." >&2
  echo "Install Rust via https://rustup.rs then open a new terminal, or run:" >&2
  echo "  source \"\$HOME/.cargo/env\"" >&2
  exit 127
fi

exec "$@"
