#!/usr/bin/env bash
set -euo pipefail
if [[ $# != 2 ]]; then
    echo "Usage: build-image.sh AMD64_AGENT_RPC IMAGE_TAG" >&2
    exit 2
fi
example="$(cd -- "$(dirname -- "${BASH_SOURCE[0]}")" && pwd)"
binary="$1"
image="$2"
file -b "$binary" | grep -E 'ELF 64-bit .*x86-64' >/dev/null
scratch="$(mktemp -d)"
trap 'unlink "$scratch/ai_agentrpc"; unlink "$scratch/serve.sh"; rmdir "$scratch"' EXIT
install -m 0755 "$binary" "$scratch/ai_agentrpc"
install -m 0755 "$example/serve.sh" "$scratch/serve.sh"
docker buildx build --load --platform linux/amd64 --tag "$image" \
    --file "$example/Dockerfile" "$scratch"
