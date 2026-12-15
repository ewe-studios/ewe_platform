#!/usr/bin/env bash
set -euo pipefail

if [[ $# -ne 5 ]]; then
    echo 'Usage: build_agent_rpc_preset_disk.sh OPERATOR ARCH IMAGE_TAG OUTPUT_DIR RELEASE_TAG' >&2
    exit 2
fi

operator=$1
arch=$2
image_tag=$3
output_dir=$4
release_tag=$5

[[ "$arch" == x86_64 || "$arch" == aarch64 ]] || { echo 'Unsupported guest architecture.' >&2; exit 2; }
[[ "$arch" == "$(uname -m)" ]] || { echo 'The preset disk needs its native Linux architecture.' >&2; exit 2; }
[[ "$release_tag" =~ ^agent_sandbox-v[0-9]+[.][0-9]+[.][0-9]+$ ]] || {
    echo 'Invalid Sandbox release tag.' >&2
    exit 2
}

root=$(cd -- "$(dirname -- "${BASH_SOURCE[0]}")/.." && pwd)
size_mib=$(python3 - "$root/ci/sandbox.toml" <<'PYTHON'
import sys
import tomllib

with open(sys.argv[1], 'rb') as config:
    print(tomllib.load(config)['agent_rpc_disk_size_mib'])
PYTHON
)
[[ "$size_mib" =~ ^[1-9][0-9]*$ ]] || { echo 'Invalid configured agent disk size.' >&2; exit 2; }

stage=$(mktemp -d "${TMPDIR:-/tmp}/agent-rpc-preset.XXXXXXXX")
cleanup() {
    rm -rf -- "$stage"
}
trap cleanup EXIT
mkdir -p "$output_dir" "$stage/build"
cat > "$stage/build/Sandboxfile" <<EOF
FROM docker:$image_tag
EOF

export EWE_SANDBOX_CONFIG_DIR="$stage/config"
export EWE_SANDBOX_CACHE_DIR="$stage/cache"
export EWE_SANDBOX_STATE_DIR="$stage/state"
mkdir -p "$EWE_SANDBOX_CONFIG_DIR" "$EWE_SANDBOX_CACHE_DIR" "$EWE_SANDBOX_STATE_DIR"

(
    cd "$stage/build"
    "$operator" image build --no-cache --size-mib "$size_mib" --tag "agent-rpc-${release_tag}" .
)

builds="$stage/build/builds"
test -s "$builds/guest.ext4"
test -s "$builds/guest.json"
test -s "$builds/guest.sha256"
(cd "$builds" && sha256sum -c guest.sha256)
e2fsck -f -n "$builds/guest.ext4"
metadata=$(debugfs -R 'stat /usr/local/bin/ai_agentrpc' "$builds/guest.ext4" 2>&1)
grep -F 'Type: regular' <<< "$metadata"
grep -E 'Mode: +0755' <<< "$metadata"

for driver in firecracker libkrun; do
    archive="agent-rpc-${driver}-${arch}.tar.gz"
    tar -czf "$output_dir/$archive" -C "$builds" guest.ext4 guest.json guest.sha256
    (cd "$output_dir" && sha256sum "$archive" > "$archive.sha256")
done
