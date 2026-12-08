#!/usr/bin/env bash
# Prepare the Ubuntu runtime files used as the Sandboxfile base.
set -euo pipefail

if [[ $# != 2 ]]; then
    echo "Usage: $0 x86_64|aarch64 OUTPUT_DIRECTORY" >&2
    exit 2
fi
case $1 in
    x86_64) platform=linux/amd64 ;;
    aarch64) platform=linux/arm64 ;;
    *) echo "Unsupported guest architecture: $1" >&2; exit 2 ;;
esac
mkdir -p "$2"
out=$(cd -- "$2" && pwd)
container=$(docker create --platform "$platform" ubuntu:24.04 sh -ec '
    apt-get update
    DEBIAN_FRONTEND=noninteractive apt-get install -y --no-install-recommends python3 ca-certificates
    apt-get clean
    rm -rf /var/lib/apt/lists/*
')
archive=
cleanup() {
    local result=$?
    docker rm "$container" >/dev/null || result=1
    if [[ -n $archive ]]; then rm -f -- "$archive" || result=1; fi
    exit "$result"
}
trap cleanup EXIT
archive=$(mktemp "$out/base.XXXXXX")
docker start -a "$container"
test "$(docker inspect --format '{{.State.ExitCode}}' "$container")" = 0
docker inspect --format '{{.Image}}' "$container" > "$out/base-image"
docker export "$container" > "$archive"
mv -- "$archive" "$out/base.tar"
