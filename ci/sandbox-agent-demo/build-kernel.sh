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
mkdir -p "$out/host"
install -m 0755 "$target/uat/agent_sandbox" "$out/host/agent_sandbox"
if [[ -e "$out/$output" ]]; then
    echo "The export directory already exists: $out/$output" >&2
    exit 1
fi
recipe=$(mktemp -d "$out/kernel-build.XXXXXX")
trap 'rm -rf -- "$recipe"' EXIT
kernel_recipe="$demo/kernels/$driver"
if [[ $driver == firecracker ]]; then kernel_recipe="$repo/backends/foundation_sandbox/examples/sandbox-agent-demo"; fi
cp "$kernel_recipe/"{Kernelfile,demo.config} "$recipe/"
(
    cd "$recipe"
    "$out/host/agent_sandbox" kernel build "--$output"
)
(
    cd "$recipe/builds/$output"
    sha256sum -c SHA256SUMS
)
mv -- "$recipe/builds/$output" "$out/$output"
