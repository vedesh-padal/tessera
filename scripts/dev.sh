#!/usr/bin/env bash
# Build the engine, the webview and the extension, then launch the Extension
# Development Host on a folder (default: the Rust fixture).
#
#   ./scripts/dev.sh              # fixture workspace
#   ./scripts/dev.sh <folder>     # any folder with a Cargo.toml
#
# The host runs with its own profile under .vscode-dev/ (gitignored), so it is
# a separate instance: it opens the folder in a new window instead of reusing
# an already-open VS Code window and leaving the dev host on Welcome with no
# folder (which loads the extension but never activates it).
set -euo pipefail

root="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
target="${1:-$root/fixtures/rust-small}"
profile="$root/.vscode-dev"

if [ ! -d "$target" ]; then
  echo "dev.sh: no such folder: $target" >&2
  exit 1
fi

cd "$root"
cargo build --workspace
pnpm -r build
mkdir -p "$profile"

exec code \
  --user-data-dir "$profile/user-data" \
  --extensions-dir "$profile/extensions" \
  --disable-workspace-trust \
  --extensionDevelopmentPath="$root/packages/extension" \
  "$target"
