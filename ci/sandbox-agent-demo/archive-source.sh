#!/usr/bin/env bash
# Export the committed source needed by the reader example builds.
set -euo pipefail
repo=$(git -C "$(dirname -- "${BASH_SOURCE[0]}")" rev-parse --show-toplevel)
git -C "$repo" archive HEAD -- Cargo.toml Cargo.lock rust-toolchain.toml .cargo \
    LICENSE LICENSE_APACHE LICENSE_MIT README.md apps backends benches bin ci crates \
    infrastructure integration integrations mobile patches scripts support tests tools
