#!/usr/bin/env bash
# Build the private libkrun runtime from pinned sources.
set -euo pipefail

stage=${1:?supply a private staging directory}
target=${2:?supply the native GNU Rust target}
toolchain=${3:?supply the pinned Rust toolchain}
target_dir=${4:?supply the shared Cargo target}
source_revision=728df8125077d0db44265f6e997c72b81b65c015
firmware_version=5.5.0+ds-1
builder=docker.io/library/debian:13-slim@sha256:8aa5a7bf5a1955bddbe7d74fcdd0b91ab30e74362a8b73af672b0481b35b44a0
case "$target" in
    x86_64-unknown-linux-gnu)
        arch=amd64
        triplet=x86_64-linux-gnu
        firmware_digest=20c37f213b618690422dd6c16e7c0a605e568c1e89447e2c7e9e6e44563f1fde
        ;;
    aarch64-unknown-linux-gnu)
        arch=arm64
        triplet=aarch64-linux-gnu
        firmware_digest=bd2482250448668e7155db054a81b7e4ba58428a1b411b3113d38923d850e727
        ;;
    aarch64-apple-darwin)
        source_revision=c4d283c233bc0ae1993c289ec2a1b4da2242f1f8
        ;;
    *) echo "Unsupported libkrun package target: $target" >&2; exit 2 ;;
esac
mkdir -p "$stage" "$target_dir"
stage=$(cd "$stage" && pwd -P)
target_dir=$(cd "$target_dir" && pwd -P)
cargo_dir=${CARGO_HOME:-"$HOME/.cargo"}
compiler=$(dirname "$(dirname "$(rustup which --toolchain "$toolchain" rustc)")")
git init -q "$stage/source"
git -C "$stage/source" fetch --depth=1 https://github.com/containers/libkrun.git "$source_revision"
git -C "$stage/source" checkout -q --detach FETCH_HEAD
test "$(git -C "$stage/source" rev-parse HEAD)" = "$source_revision"

if [[ "$target" == aarch64-apple-darwin ]]; then
    zig_version=0.17.1
    zig_digest=75f1bc7a1e9852f17ec9a0c1895f767c4ec56d46bc8a834920eece1d0359dd8d
    zig="zig-aarch64-macos-$zig_version"
    curl --fail --silent --show-error --location --proto '=https' --proto-redir '=https' --retry 2 \
        "https://ziglang.org/download/$zig_version/$zig.tar.xz" -o "$stage/zig.tar.xz"
    printf '%s  %s\n' "$zig_digest" "$stage/zig.tar.xz" | sha256sum -c -
    tar -xf "$stage/zig.tar.xz" -C "$stage"
    ln -s "$target_dir" "$stage/source/target"
    (
        cd "$stage/source"
        export CC_LINUX="$stage/$zig/zig cc -target aarch64-linux-musl"
        export CARGO_PROFILE_RELEASE_PANIC=abort CARGO_PROFILE_RELEASE_LTO=false
        export ZIG_LOCAL_CACHE_DIR="$stage/zig-cache" ZIG_GLOBAL_CACHE_DIR="$stage/zig-cache"
        cargo "+$toolchain" rustc --locked --release --target "$target" \
            -p libkrun --features blk,net --lib --crate-type staticlib
    )
    install -m 0644 "$target_dir/$target/release/libkrun.a" "$stage/libkrun.a"

    # Use the pinned Arm64 Sequoia bottle on supported macOS hosts.
    firmware_digest=d48135d2fe214387aedc924654c54dadd7278db5a495f67b5ceb0fc8b6b026f5
    token=$(curl --fail --silent --show-error --proto '=https' \
        'https://ghcr.io/token?service=ghcr.io&scope=repository:homebrew/core/libkrunfw:pull' |
        python3 -c 'import json, sys; print(json.load(sys.stdin)["token"])')
    curl --fail --silent --show-error --location --proto '=https' --proto-redir '=https' --retry 2 \
        -H "Authorization: Bearer $token" \
        "https://ghcr.io/v2/homebrew/core/libkrunfw/blobs/sha256:$firmware_digest" -o "$stage/firmware.tar.gz"
    printf '%s  %s\n' "$firmware_digest" "$stage/firmware.tar.gz" | sha256sum -c -
    firmware_root=libkrunfw/5.6.4
    tar -xzf "$stage/firmware.tar.gz" -C "$stage" \
        "$firmware_root/lib/libkrunfw.5.dylib" \
        "$firmware_root/LICENSE-GPL-2.0-only" "$firmware_root/LICENSE-LGPL-2.1-only"
    install -m 0644 "$stage/$firmware_root/lib/libkrunfw.5.dylib" "$stage/libkrunfw.5.dylib"
    for license in GPL-2.0-only LGPL-2.1-only; do
        install -m 0644 "$stage/$firmware_root/LICENSE-$license" "$stage/LICENSE.libkrunfw-$license"
    done
    install_name_tool -id libkrunfw.5.dylib "$stage/libkrunfw.5.dylib"
    codesign --force --sign - "$stage/libkrunfw.5.dylib"
    codesign --verify --strict "$stage/libkrunfw.5.dylib"
    otool -L "$stage/libkrunfw.5.dylib" |
        awk 'NR > 2 && $1 !~ /^\/(usr\/lib|System\/Library)\// { print; bad=1 } END { exit bad }'
    install -m 0644 "$stage/source/LICENSE" "$stage/LICENSE.libkrun"
    exit 0
fi

# These two firmware digests come from the signed Debian package index.
firmware="libkrunfw5_${firmware_version}_$arch.deb"
curl --fail --silent --show-error --location --proto '=https' --proto-redir '=https' --retry 2 \
    "https://deb.debian.org/debian/pool/main/libk/libkrunfw/$firmware" -o "$stage/$firmware"
printf '%s  %s\n' "$firmware_digest" "$stage/$firmware" | sha256sum -c -

docker run --rm -i --platform "linux/$arch" \
    -v "$stage:/stage" -v "$target_dir:$target_dir" \
    -v "$cargo_dir:/cargo" -v "$compiler:/compiler:ro" \
    -e CARGO_HOME=/cargo -e "CARGO_TARGET_DIR=$target_dir" \
    -e "BUILD_UID=$(id -u)" -e "BUILD_GID=$(id -g)" \
    -e "BUILD_TARGET=$target" -e "GNU_TRIPLET=$triplet" -e "FIRMWARE_FILE=$firmware" \
    "$builder" bash -se <<'BUILD'
apt-get update
apt-get install -y --no-install-recommends ca-certificates clang gcc libc6-dev libclang-dev pkg-config
export PATH="/compiler/bin:$PATH"
export LD_LIBRARY_PATH=/compiler/lib
export RUSTC=/compiler/bin/rustc
export CARGO_PROFILE_RELEASE_PANIC=abort CARGO_PROFILE_RELEASE_LTO=false
export HOME=/stage
cd /stage
setpriv --reuid "$BUILD_UID" --regid "$BUILD_GID" --clear-groups \
    dpkg-deb -x "$FIRMWARE_FILE" firmware
cd /stage/source
setpriv --reuid "$BUILD_UID" --regid "$BUILD_GID" --clear-groups \
    cargo rustc --locked --release --target "$BUILD_TARGET" -p libkrun --features blk,net --lib --crate-type staticlib
install -m 0644 -o "$BUILD_UID" -g "$BUILD_GID" \
    "$CARGO_TARGET_DIR/$BUILD_TARGET/release/libkrun.a" /stage/libkrun.a
install -m 0644 -o "$BUILD_UID" -g "$BUILD_GID" \
    "/stage/firmware/usr/lib/$GNU_TRIPLET/libkrunfw.so.5.5.0" /stage/libkrunfw.so.5
install -m 0644 -o "$BUILD_UID" -g "$BUILD_GID" \
    /stage/firmware/usr/share/doc/libkrunfw5/copyright /stage/COPYRIGHT.libkrunfw
BUILD
install -m 0644 "$stage/source/LICENSE" "$stage/LICENSE.libkrun"
