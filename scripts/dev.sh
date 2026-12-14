#!/usr/bin/env bash
# Build the engine, the webview and the extension, then launch the Extension
# Development Host on the Rust fixture.
#
#   ./scripts/dev.sh            # fixture workspace
#   ./scripts/dev.sh <folder>   # any folder with a Cargo.toml
set -euo pipefail

root="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
target="${1:-$root/fixtures/rust-small}"

cd "$root"
cargo build --workspace
pnpm -r build

# The flag must come before the folder, or `code` treats the extension path as
# another workspace folder and never starts the development host.
exec code --extensionDevelopmentPath="$root/packages/extension" "$target"
