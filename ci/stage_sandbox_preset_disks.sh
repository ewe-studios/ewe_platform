#!/usr/bin/env bash
# The Worker archive travels separately. Transfer only the four disks and their checksums.
set -euo pipefail
source_dir=${1:?Missing disk directory}
destination=${2:?Missing destination}
for driver in firecracker libkrun; do
  for arch in x86_64 aarch64; do
    archive="agent-rpc-$driver-$arch.tar.gz"
    for name in "$archive" "$archive.sha256"; do
      file="$source_dir/$name"
      if [[ ! -f "$file" || ! -s "$file" || -L "$file" ]]; then
        echo "Missing or invalid preset file: $name" >&2
        exit 1
      fi
      ln "$file" "$destination/$name"
    done
  done
done
