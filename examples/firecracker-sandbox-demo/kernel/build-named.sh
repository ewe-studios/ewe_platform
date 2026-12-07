#!/usr/bin/env bash
# Build one named kernel and test recipe failures before image publication.
set -euo pipefail

cli=$1
cache=$2
work=$3
recipe_dir=$(cd -- "$(dirname -- "${BASH_SOURCE[0]}")" && pwd)
mkdir -- "$work"
cp -- "$recipe_dir/Kernelfile" "$recipe_dir/packet-capture.config" "$work/"
export EWE_SANDBOX_CACHE_DIR=$cache

# The source is the same archive as the short form. The query selects the
# caller-supplied checksum path without changing the downloaded bytes.
url='https://cdn.kernel.org/pub/linux/kernel/v6.x/linux-6.1.155.tar.xz?kernelfile=1'
source_sha=c29387aeee085fbcbd91236224b9df805063bac43615e75cea2c6b29604a5c73
wrong_sha=$(printf '%064d' 0)
bad="$work/Badfile"
printf 'FROM "%s" WITH_SHA %s\nPROFILE firecracker/x86_64\n' "$url" "$wrong_sha" > "$bad"
if "$cli" kernel build --file "$bad" --tag packet-capture >"$work/wrong.log" 2>&1; then
    echo 'The first download with a wrong checksum passed.' >&2
    exit 1
fi
grep -Fi 'hash mismatch' "$work/wrong.log"
test ! -e "$bad.lock"
test ! -e "$cache/kernel-build/tags/packet-capture"

file="$work/Kernelfile"
sed -i "1c FROM \"$url\" WITH_SHA $source_sha" "$file"
"$cli" kernel build --file "$file" --tag packet-capture
tag="$cache/kernel-build/tags/packet-capture"
read -r key < <(cat "$tag"; printf '\n')
entry="$cache/kernel-build/entries/$key"
grep -Fx 'CONFIG_PACKET=y' "$entry/resolved.config"
grep -Fx 'CONFIG_PACKET_DIAG=y' "$entry/resolved.config"
grep -F "$source_sha" "$file.lock"
cp -- "$file.lock" "$work/saved.lock"

sed -i "1c FROM \"$url\" WITH_SHA $wrong_sha" "$file"
if "$cli" kernel build --file "$file" --tag packet-capture >"$work/conflict.log" 2>&1; then
    echo 'A source checksum that conflicts with the lock passed.' >&2
    exit 1
fi
grep -Fi 'hash mismatch' "$work/conflict.log"
cmp "$file.lock" "$work/saved.lock"
test "$(cat "$tag")" = "$key"

# A separate recipe disables a required built-in storage driver. The existing
# tag is already present and must keep its verified target.
printf 'FROM linux:6.1.155\nPROFILE firecracker/x86_64\nCONFIG ./no-disk.config\n' > "$bad"
printf '# CONFIG_VIRTIO_BLK is not set\n' > "$work/no-disk.config"
if "$cli" kernel build --file "$bad" --tag packet-capture >"$work/no-disk.log" 2>&1; then
    echo 'A recipe with no built-in disk driver passed.' >&2
    exit 1
fi
grep -F 'CONFIG_VIRTIO_BLK' "$work/no-disk.log"
test ! -e "$bad.lock"
test "$(cat "$tag")" = "$key"
cp -- "$work/saved.lock" "$cache/kernel-build/Kernelfile.lock"
