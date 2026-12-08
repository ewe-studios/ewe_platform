#!/usr/bin/env bash
# Verify a Kernelfile build and record the input checks for the native demo.
set -euo pipefail
if [[ $# != 3 ]]; then
    echo "Usage: $0 x86_64|aarch64 KERNEL_EXPORT_DIRECTORY BUNDLE_DIRECTORY" >&2
    exit 2
fi
arch=$1
src=$(cd -- "$2" && pwd)
out=$(cd -- "$3" && pwd)
case "$arch" in
    x86_64) kernel=vmlinux ;;
    aarch64) kernel=Image ;;
    *) echo "Unsupported guest architecture: $arch" >&2; exit 2 ;;
esac
(
    cd "$src"
    shasum -a 256 -c SHA256SUMS
)
cp "$src/$kernel" "$out/$kernel"
python3 - "$src/build.json" > "$out/kernel-release" <<'PY'
import json
import sys

with open(sys.argv[1]) as file:
    release = json.load(file)["release"]
if not release.endswith(("-ewe-agent-libkrun", "-ewe-agent-firecracker")):
    raise SystemExit(f"The kernel has no demo release suffix: {release}")
print(release)
PY
cp "$src/build.json" "$out/kernel-build.json"
(
    cd "$out"
    shasum -a 256 "$kernel" kernel-release kernel-build.json base.tar \
        "agent_sandbox-$arch" ai_agentrpc agent_demo_client > SHA256SUMS
)
