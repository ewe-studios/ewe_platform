#!/usr/bin/env bash
# Build the guest and both driver kernels for this Linux architecture.
set -euo pipefail

tag=${1:?supply a stable release tag}
operator=${2:?supply an absolute path to the build operator}
[[ "$tag" =~ ^agent_sandbox-v[0-9]+[.][0-9]+[.][0-9]+$ ]] || {
    echo 'Use a stable sandbox release tag.' >&2
    exit 2
}

arch=$(uname -m)
case "$(uname -s):$arch" in
    Linux:x86_64)
        target=amd64
        kernel_name=vmlinux
        ;;
    Linux:aarch64)
        target=arm64
        kernel_name=Image
        ;;
    *)
        echo 'Build release guests on AMD64 or Arm64 Linux.' >&2
        exit 2
        ;;
esac

recipe_dir=$(cd -- "$(dirname -- "${BASH_SOURCE[0]}")/sandbox-release" && pwd)
dist="$PWD/dist"
mkdir -p "$dist"
working=$(mktemp -d)
trap 'rm -rf -- "$working"' EXIT

pack() {
    local name=$1 contents=$2
    shift 2
    tar -czf "$dist/$name" -C "$contents" "$@"
    (
        cd "$dist"
        sha256sum "$name" > "$name.sha256"
    )
}

cp "$recipe_dir/guest/Sandboxfile" "$working/"
(
    cd "$working"
    "$operator" image build --size-mib 128 .
    cd builds
    sha256sum -c guest.sha256
)
pack "linux-build-$tag-$arch.tar.gz" "$working/builds" guest.ext4 guest.json guest.sha256

for driver in firecracker libkrun; do
    recipe="$working/$driver"
    mkdir "$recipe"
    cp "$recipe_dir/$driver/Kernelfile" "$recipe/"
    (
        cd "$recipe"
        "$operator" kernel build "--$target"
        cd "builds/$target"
        sha256sum -c SHA256SUMS
    )
    pack "build-kernel-$tag-$driver-$arch.tar.gz" "$recipe/builds/$target" \
        "$kernel_name" build.json resolved.config SHA256SUMS
done
