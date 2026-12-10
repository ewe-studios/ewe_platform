#!/usr/bin/env bash
# Build the private Linux libraries from pinned sources for a sandbox package.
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
export HOME=/stage
cd /stage
setpriv --reuid "$BUILD_UID" --regid "$BUILD_GID" --clear-groups \
    dpkg-deb -x "$FIRMWARE_FILE" firmware
cd /stage/source
setpriv --reuid "$BUILD_UID" --regid "$BUILD_GID" --clear-groups \
    cargo build --locked --release --target "$BUILD_TARGET" -p libkrun --features blk,net
install -m 0644 -o "$BUILD_UID" -g "$BUILD_GID" \
    "$CARGO_TARGET_DIR/$BUILD_TARGET/release/libkrun.so" /stage/libkrun.so.1
install -m 0644 -o "$BUILD_UID" -g "$BUILD_GID" \
    "/stage/firmware/usr/lib/$GNU_TRIPLET/libkrunfw.so.5.5.0" /stage/libkrunfw.so.5
install -m 0644 -o "$BUILD_UID" -g "$BUILD_GID" \
    /stage/firmware/usr/share/doc/libkrunfw5/copyright /stage/COPYRIGHT.libkrunfw
BUILD
install -m 0644 "$stage/source/LICENSE" "$stage/LICENSE.libkrun"
