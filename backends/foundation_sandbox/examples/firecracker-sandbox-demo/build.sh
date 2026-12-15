#!/usr/bin/env bash
# Build a new guest image and kernel using a released or source-built command.
set -euo pipefail

demo_dir=$(cd -- "$(dirname -- "${BASH_SOURCE[0]}")" && pwd)
repo=$(cd -- "$demo_dir/../../../.." && pwd)
source "$demo_dir/demo.conf"
source_build=false
if [[ ${1:-} == --source ]]; then
    source_build=true
    shift
fi
if [[ $# -ne 1 || $(uname -s) != Linux || $(uname -m) != x86_64 ]]; then
    echo "Usage on x86-64 Linux: $0 [--source] ARTIFACT_DIRECTORY" >&2
    exit 2
fi
mkdir -p -- "$1"
out=$(cd -- "$1" && pwd)
if [[ -n $(find "$out" -mindepth 1 -maxdepth 1 -print -quit) ]]; then
    echo "The artifact directory must be empty: $out" >&2
    exit 2
fi

work=$(mktemp -d "${TMPDIR:-/tmp}/ewe-fc-build.XXXXXX")
cleanup() {
    local status=$?
    trap - EXIT
    if ! sudo rm -rf --one-file-system -- "$work"; then
        status=1
    fi
    exit "$status"
}
trap cleanup EXIT

programs=(agent_sandbox)
if "$source_build"; then
    cd -- "$repo"
    rustup target add x86_64-unknown-linux-musl
    cargo build --locked -p foundation_sandbox --profile uat --features "cli images installer" --bin agent_sandbox
    RUSTFLAGS="-C linker=rust-lld -C link-self-contained=yes" \
        cargo build --locked -p foundation_sandbox --profile agent \
        --target x86_64-unknown-linux-musl --no-default-features --features "cli slave" --bin agent_sandbox
    cargo_target=$(cargo metadata --locked --no-deps --format-version 1 | python3 -c 'import json, sys; print(json.load(sys.stdin)["target_directory"])')
    install -m 0755 "$cargo_target/uat/agent_sandbox" "$out/agent_sandbox"
    install -m 0755 "$cargo_target/x86_64-unknown-linux-musl/agent/agent_sandbox" "$out/agent_sandbox-x86_64"

    file "$out/agent_sandbox-x86_64"
    program_headers=$(readelf -l "$out/agent_sandbox-x86_64")
    if [[ "$program_headers" == *INTERP* ]]; then
        printf 'The guest program must be a static Linux executable.\n' >&2
        exit 1
    fi
    programs+=(agent_sandbox-x86_64)
else
    if ! cli=$(command -v agent_sandbox); then
        printf 'Install the release first with scripts/sandbox/install-release.sh, then add its bin directory to PATH.\n' >&2
        exit 1
    fi
    install -m 0755 -- "$cli" "$out/agent_sandbox"
fi

copy_named_kernel() {
    local source=$1 target=$2
    mkdir -p -- "$target"
    cp -R --sparse=always -- "$source/entries" "$source/tags" "$source/Kernelfile.lock" "$target/"
}

build_guest_artifacts() {
    guest_root="$work/root"
    mkdir -- "$guest_root"
    test -z "$(find "$guest_root" -mindepth 1 -maxdepth 1 -print -quit)"
    printf 'Guest staging starts with an empty directory.\n'
    sudo debootstrap --variant=minbase --include=python3,ca-certificates \
        --keyring=/usr/share/keyrings/ubuntu-archive-keyring.gpg \
        "$DEMO_UBUNTU_SUITE" "$guest_root" "$DEMO_UBUNTU_MIRROR"
    sudo install -d -m 0755 "$guest_root/opt/firecracker-demo"
    sudo install -m 0644 "$demo_dir/server.py" "$demo_dir/check_internet.py" "$guest_root/opt/firecracker-demo/"
    sudo chroot "$guest_root" /usr/bin/dpkg-query -W python3 ca-certificates
    sudo chroot "$guest_root" /usr/bin/python3 --version
    sudo test -s "$guest_root/etc/ssl/certs/ca-certificates.crt"
    python_path=$(sudo chroot "$guest_root" /usr/bin/readlink -f /usr/bin/python3)

    # The formatter reads the staged package files with their original permissions.
    # The generated image moves to the artifact directory before the staging tree goes.
    cache="$work/cache"
    image_key=$(sudo env EWE_SANDBOX_CONFIG_DIR="$work/image-config" \
        EWE_SANDBOX_STATE_DIR="$work/image-state" EWE_SANDBOX_CACHE_DIR="$cache" \
        EWE_SANDBOX_REGISTRY_DIR="$work/image-registry" "$out/agent_sandbox" image create \
        --from-dir "$guest_root" --size-mib "$DEMO_IMAGE_SIZE_MIB")
    [[ "$image_key" =~ ^[a-f0-9]{32}$ ]]
    printf 'agent_sandbox image create stored %s.\n' "$image_key"
    sudo cp --sparse=always -- "$cache/images/store/$image_key/rootfs.ext4" "$out/rootfs.ext4"
    sudo chown "$(id -u):$(id -g)" "$out/rootfs.ext4"
    image_bytes=$(stat -c '%s' "$out/rootfs.ext4")
    test "$image_bytes" -eq "$((DEMO_IMAGE_SIZE_MIB * 1024 * 1024))"
    printf 'Saved ext4 image size is %s bytes.\n' "$image_bytes"
    debugfs -R "stat $python_path" "$out/rootfs.ext4" | grep -F 'Inode:'
    debugfs -R 'stat /etc/ssl/certs/ca-certificates.crt' "$out/rootfs.ext4" | grep -F 'Inode:'
    debugfs -R 'cat /opt/firecracker-demo/server.py' "$out/rootfs.ext4" | cmp - "$demo_dir/server.py"
    printf 'The ext4 image contains the Python binary, certificate bundle, and service source.\n'

    if [[ ${EWE_DEMO_NAMED_KERNEL:-0} == 1 ]]; then
        EWE_SANDBOX_CONFIG_DIR="$work/kernel-config" \
            EWE_SANDBOX_STATE_DIR="$work/kernel-state" EWE_SANDBOX_REGISTRY_DIR="$work/kernel-registry" \
            bash "$demo_dir/kernel/build-named.sh" "$out/agent_sandbox" "$work/kernel-cache" "$work/kernel-recipe"
        base_store="$out/cache/images/store/$image_key"
        mkdir -p -- "$base_store"
        copy_named_kernel "$work/kernel-cache/kernel-build" "$out/cache/kernel-build"
        mv -- "$out/rootfs.ext4" "$base_store/rootfs.ext4"
        sudo cp -- "$cache/images/store/$image_key/manifest.json" "$base_store/manifest.json"
        sudo chown "$(id -u):$(id -g)" "$base_store/manifest.json"
        printf '%s\n' "$image_key" > "$out/named-base-key"
    else
        "$demo_dir/kernel/build.sh" "$out"
    fi
}

if [[ -n "${EWE_DEMO_REUSE_GUESTS:-}" ]]; then
    prior=$(cd -- "$EWE_DEMO_REUSE_GUESTS" && pwd)
    (cd -- "$prior" && sha256sum --strict --check SHA256SUMS)
    if [[ -f "$prior/named-base-key" ]]; then
        mkdir -- "$out/cache"
        cp -R --sparse=always -- "$prior/cache/images" "$out/cache/"
        copy_named_kernel "$prior/cache/kernel-build" "$out/cache/kernel-build"
        cp -- "$prior/named-base-key" "$out/named-base-key"
    else
        for file in rootfs.ext4 vmlinux kernel-release kernel-provenance.txt; do
            cp --sparse=always -- "$prior/$file" "$out/$file"
        done
    fi
    printf 'Reused the verified guest image and kernel. The current host command will use those files.\n'
else
    build_guest_artifacts
fi

(
    cd -- "$out"
    if [[ -f named-base-key ]]; then
        sha256sum "${programs[@]}" named-base-key > SHA256SUMS
        find cache -type f -print0 | sort -z | xargs -0 sha256sum >> SHA256SUMS
    else
        sha256sum "${programs[@]}" rootfs.ext4 vmlinux kernel-release kernel-provenance.txt > SHA256SUMS
    fi
    sha256sum --strict --check SHA256SUMS
)
