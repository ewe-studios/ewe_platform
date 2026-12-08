#!/usr/bin/env bash
# Build one checked Kernelfile with the Linux host command.
set -euo pipefail
if [[ $# != 3 || $(uname -s) != Linux ]]; then
    echo "Usage on Linux: $0 libkrun|firecracker x86_64|aarch64 BUNDLE_DIRECTORY" >&2
    exit 2
fi
driver=$1
arch=$2
case "$driver" in
    libkrun | firecracker) ;;
    *) echo "Unsupported driver: $driver" >&2; exit 2 ;;
esac
case "$arch" in
    x86_64) output=amd64 ;;
    aarch64) output=arm64 ;;
    *) echo "Unsupported guest architecture: $arch" >&2; exit 2 ;;
esac
demo=$(cd -- "$(dirname -- "${BASH_SOURCE[0]}")" && pwd)
out=$(cd -- "$3" && pwd)
repo=$(cd -- "$demo/../.." && pwd)
cd "$repo"
cargo build --locked --profile uat -p foundation_sandbox --no-default-features \
    --features installer,images,firecracker --bin agent_sandbox
target=$(cargo metadata --locked --no-deps --format-version 1 |
    python3 -c 'import json, sys; print(json.load(sys.stdin)["target_directory"])')
install -m 0755 "$target/uat/agent_sandbox" "$out/agent_sandbox-linux"
mkdir -p "$out/kernel"
cp "$demo/kernels/$driver/"{Kernelfile,demo.config} "$out/kernel/"
(
    cd "$out/kernel"
    "$out/agent_sandbox-linux" kernel build "--$output"
)
"$demo/pack-kernel.sh" "$arch" "$out/kernel/builds/$output" "$out"
