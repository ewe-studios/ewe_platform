#!/usr/bin/env bash
# Build the guest programs in the project Linux test container.
set -euo pipefail

if [[ $# != 2 || $(uname -s) != Linux ]]; then
    echo "Usage on Linux: $0 x86_64|aarch64 OUTPUT_DIRECTORY" >&2
    exit 2
fi
arch=$1
case "$arch" in
    x86_64 | aarch64) ;;
    *) echo "Unsupported guest architecture: $arch" >&2; exit 2 ;;
esac
mkdir -p "$2"
out=$(cd -- "$2" && pwd)
repo=$(cd -- "$(dirname -- "${BASH_SOURCE[0]}")/../.." && pwd)
cd "$repo"

guest_target="$arch-unknown-linux-musl"
rpc_target="$arch-unknown-linux-gnu"
rustup target add "$guest_target" "$rpc_target"
if [[ $(uname -m) != "$arch" ]]; then
    compiler="$arch-linux-gnu-gcc"
    command -v "$compiler" >/dev/null || {
        echo "Install the cross compiler $compiler before the build." >&2
        exit 1
    }
    linker=$(command -v ld.lld) || {
        echo 'Install the LLVM linker (ld.lld) before the build.' >&2
        exit 1
    }
    tools=$(mktemp -d)
    cross_linker="$tools/$arch-linux-gnu-ld.lld"
    trap 'unlink "$cross_linker"; rmdir "$tools"' EXIT
    ln -s "$linker" "$cross_linker"
    export PATH="$tools:$PATH"
    compiler_var="CARGO_TARGET_${arch^^}_UNKNOWN_LINUX_GNU_LINKER"
    export "$compiler_var=$compiler"
fi
RUSTFLAGS="-C linker=rust-lld -C link-self-contained=yes" \
    cargo build --locked -p foundation_sandbox --profile agent \
    --target "$guest_target" --no-default-features --features "cli slave" --bin agent_sandbox
CARGO_PROFILE_UAT_DEBUG=0 CARGO_PROFILE_UAT_STRIP=debuginfo \
    cargo build --locked -p foundation_ai_agentrpc --profile uat \
    --target "$rpc_target" --no-default-features --features multi \
    --bin ai_agentrpc --example agent_demo_client
target=$(cargo metadata --locked --no-deps --format-version 1 |
    python3 -c 'import json, sys; print(json.load(sys.stdin)["target_directory"])')
install -m 0755 "$target/$guest_target/agent/agent_sandbox" "$out/agent_sandbox-$arch"
install -m 0755 "$target/$rpc_target/uat/ai_agentrpc" "$out/ai_agentrpc"
install -m 0755 "$target/$rpc_target/uat/examples/agent_demo_client" "$out/agent_demo_client"
