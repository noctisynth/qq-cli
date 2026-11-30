#!/bin/sh
# Native Apple Silicon Rust checks; Windows packaging/PowerShell gates remain separate.
set -eu
cd "$(CDPATH= cd -- "$(dirname -- "$0")/.." && pwd -P)"
if [ "$(uname -s)" != Darwin ] || [ "$(uname -m)" != arm64 ]; then
    echo "This check requires native Apple Silicon macOS." >&2
    exit 1
fi
TMPDIR=$(CDPATH= cd -- "${TMPDIR:-/tmp}" && pwd -P)
export TMPDIR
python3 -m unittest discover -s scripts/tests -v
node --test tests/friend_requests.cjs tests/macos_adapter.cjs tests/macos_entry.cjs
cargo fmt --all -- --check
cargo clippy --all-targets --offline --locked -- -D warnings
cargo test --lib --offline --locked
cargo test --test '*' --offline --locked
cargo build --release --offline --locked --target aarch64-apple-darwin
