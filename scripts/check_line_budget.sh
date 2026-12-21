#!/usr/bin/env bash
# AGENTS.md §12：手写源文件 MUST ≤ 700 行。
set -euo pipefail
ROOT="$(cd "$(dirname "$0")/.." && pwd)"
LIMIT=700
fail=0

check() {
  local path="$1"
  local lines
  lines="$(wc -l < "$path" | tr -d ' ')"
  if [[ "$lines" -gt "$LIMIT" ]]; then
    printf '%s\t%s\n' "$lines" "${path#"$ROOT"/}"
    fail=1
  fi
}

while IFS= read -r -d '' f; do
  check "$f"
done < <(find "$ROOT/src-tauri/src" -type f -name '*.rs' -print0)

while IFS= read -r -d '' f; do
  check "$f"
done < <(find "$ROOT/frontend/src" "$ROOT/frontend/tests" -type f \( -name '*.ts' -o -name '*.tsx' \) -print0)

check "$ROOT/AGENTS.md"

if [[ "$fail" -ne 0 ]]; then
  echo "error: handwritten source exceeds ${LIMIT} lines (AGENTS §12)" >&2
  exit 1
fi
echo "line budget ok (≤${LIMIT})"
