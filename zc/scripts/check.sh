#!/usr/bin/env bash
set -euo pipefail

cd "$(dirname "$0")/.."

git diff --cached --check
cargo fmt --check
cargo build --locked
cargo test --locked
cargo clippy --locked --all-targets -- -D warnings
